//! The host half of the Git status page (`git_status`): reading the
//! repository into a snapshot, fetching a file's diff when it's
//! expanded, and running what the page's keys and menus ask for -- all
//! off the UI thread, through the same page machinery the project pages
//! use (`pages.rs`).

use super::pages::{PageEvent, PageModel};
use super::*;
use crate::git_status::{Action, Compose, Confirm, DiffState, GitStatus, Job, Op, PickRef, Section, Snapshot};
use crate::page::Role as PageRole;
use fenix_git::oplog::{self, Undo};
use fenix_git::{ApplyTarget, CommitKind, ResetMode};

/// Commits listed in the Unpushed/Unpulled sections at most.
const COMMIT_LIMIT: usize = 50;
/// What stash `index` holds, for the page to show under it.
fn read_stash(root: &Path, index: usize) -> crate::git_status::StashView {
    use crate::git_status::StashView;
    match fenix_git::stash_contents(root, index) {
        Ok(text) => {
            let files = fenix_diff::parse(&text);
            if files.is_empty() {
                StashView::Empty("nothing in it".to_string())
            } else {
                StashView::Loaded(files)
            }
        }
        Err(e) => StashView::Empty(first_line(&e)),
    }
}

/// Commits in Recent.
const RECENT: usize = 10;

/// A scoped thread's result, or nothing if it panicked.
fn joined<T: Default>(handle: std::thread::ScopedJoinHandle<'_, T>) -> T {
    handle.join().unwrap_or_default()
}

/// Everything the page shows. The reads are separate `git` runs, which
/// cost a process start each -- tens of milliseconds, more on Windows --
/// so they run side by side rather than one after another; and the
/// working tree's state, what an operation most often changed, goes to
/// `first` as soon as it's read, ahead of the rest.
fn read_snapshot(root: &Path, base: Option<&str>, first: impl FnOnce(&Option<fenix_git::RepoStatus>, &[fenix_git::FileEntry])) -> Snapshot {
    std::thread::scope(|s| {
        let based = s.spawn(|| fenix_git::resolve_base(root, base).and_then(|b| fenix_git::ahead_behind(root, &b, "HEAD").map(|(ahead, behind)| (b, ahead, behind))));
        let recent = s.spawn(|| fenix_git::list_commits(root, RECENT));
        let log = s.spawn(|| oplog::entries(root, 200));
        let numstat = |staged: bool| s.spawn(move || fenix_git::working_numstat(root, staged));
        let (unstaged_stats, staged_stats) = (numstat(false), numstat(true));
        let push_remote = s.spawn(|| fenix_git::default_remote(root));
        let stashes = s.spawn(|| fenix_git::list_stashes(root));
        let tags = s.spawn(|| fenix_git::list_tags(root));
        let gone = s.spawn(|| fenix_git::list_branches(root).into_iter().filter(|b| b.upstream_gone && !b.current).map(|b| b.name).collect::<Vec<_>>());
        let worktrees = s.spawn(|| {
            fenix_git::list_worktrees(root)
                .into_iter()
                .map(|mut w| {
                    w.path = std::fs::canonicalize(&w.path).map(fenix_lsp::normalize).unwrap_or(w.path);
                    w
                })
                .collect::<Vec<_>>()
        });

        let (status, files) = fenix_git::status_and_files(root);
        first(&status, &files);
        let upstream = status.as_ref().and_then(|s| s.upstream.clone());
        let branch = status.as_ref().map(|s| s.branch.clone()).unwrap_or_default();
        let between = |from: String, to: String| s.spawn(move || fenix_git::commits_between(root, &from, &to, COMMIT_LIMIT));
        let base = joined(based);
        let (unpulled, unpushed) = match &upstream {
            Some(upstream) => {
                let (pulled, pushed) = (between("HEAD".into(), upstream.clone()), between(upstream.clone(), "HEAD".into()));
                (joined(pulled), joined(pushed))
            }
            // With nothing pushed yet, what this branch has that its base
            // doesn't is what a first push would send.
            None => match &base {
                Some((b, ..)) if *b != branch && !b.ends_with(&format!("/{branch}")) => (Vec::new(), joined(between(b.clone(), "HEAD".into()))),
                _ => (Vec::new(), Vec::new()),
            },
        };
        let recent = joined(recent);
        let log = joined(log);
        let now = now_millis();
        let undone = undone_times(&log);
        let ops = log
            .into_iter()
            .take(30)
            .map(|e| Op { age: now.saturating_sub(e.time) / 1000, undoable: e.undo.possible(), undone: undone.contains(&e.time), ok: e.ok, time: e.time, label: e.label })
            .collect();
        let mut stats = std::collections::HashMap::new();
        for (staged, handle) in [(false, unstaged_stats), (true, staged_stats)] {
            for (path, added, removed) in joined(handle) {
                stats.insert((staged, path), (added, removed));
            }
        }
        Snapshot {
            tags: joined(tags),
            stats,
            ops,
            head_subject: recent.first().map(|c| c.message.clone()),
            push_remote: joined(push_remote),
            base,
            fetched_secs_ago: fenix_git::seconds_since_fetch(root),
            files,
            stashes: joined(stashes),
            unpulled,
            unpushed,
            recent,
            in_progress: fenix_git::in_progress(root).map(|op| op.label()),
            gone: joined(gone),
            worktrees: joined(worktrees),
            status,
        }
    })
}

fn read_diff(root: &Path, section: Section, path: &str) -> DiffState {
    let text = match section {
        // A new folder: what's in it.
        Section::Untracked if path.ends_with('/') => {
            let files = fenix_git::untracked_in(root, path);
            let shown: Vec<&str> = files.iter().take(8).map(|f| f.strip_prefix(path).unwrap_or(f)).collect();
            let more = files.len().saturating_sub(shown.len());
            let tail = if more > 0 { format!(", and {more} more") } else { String::new() };
            return DiffState::Empty(format!("{}: {}{tail}", crate::git_status::count(files.len(), "new file"), shown.join(", ")));
        }
        // A new file: its contents, as a patch adding them all.
        Section::Untracked => fenix_git::untracked_diff(root, path),
        _ => fenix_git::file_diff(root, path, section == Section::Staged),
    };
    match text {
        Ok(text) => match fenix_diff::parse(&text).into_iter().next() {
            Some(diff) if diff.is_binary => DiffState::Empty("a binary file -- no text to show".to_string()),
            Some(diff) if !diff.hunks.is_empty() => DiffState::Loaded(Box::new(diff)),
            _ => DiffState::Empty("no changes left to show".to_string()),
        },
        Err(e) => DiffState::Empty(first_line(&e)),
    }
}

fn now_millis() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// The times of the entries a later "undo #time: ..." entry took back.
fn undone_times(entries: &[oplog::Entry]) -> Vec<u64> {
    entries.iter().filter_map(|e| e.label.strip_prefix("undo #")?.split(':').next()?.parse().ok()).collect()
}

/// What `U` with nothing chosen undoes: the newest operation that
/// worked, can be taken back, and hasn't been.
fn latest_undoable(entries: &[oplog::Entry]) -> Option<&oplog::Entry> {
    let undone = undone_times(entries);
    entries.iter().find(|e| e.ok && e.undo.possible() && !undone.contains(&e.time))
}

/// The question to ask before undoing: what it'll do, from the log.
fn plan_undo(root: &Path, time: Option<u64>) -> Result<Confirm, String> {
    let entries = oplog::entries(root, 200);
    let entry = match time {
        Some(t) => entries.iter().find(|e| e.time == t).ok_or("that operation isn't in the log any more")?,
        None => latest_undoable(&entries).ok_or("nothing Fenix ran here can be undone")?,
    };
    if let Undo::Not(why) = &entry.undo {
        return Err(format!("{} can't be undone: {why}", entry.label));
    }
    if !entry.ok {
        return Err(format!("{} failed, so there's nothing to undo", entry.label));
    }
    let now = now_millis();
    let detail = oplog::preview(root, &entry.undo)
        .into_iter()
        .map(|line| {
            let role = if line.starts_with('+') {
                PageRole::Good
            } else if line.starts_with('-') {
                PageRole::Bad
            } else {
                PageRole::Muted
            };
            (role, line)
        })
        .collect();
    Ok(Confirm {
        question: format!("Undo \"{}\" ({})?", entry.label, crate::git_status::ago(now.saturating_sub(entry.time) / 1000)),
        detail,
        choices: vec![('y', "undo it".to_string(), Job::Undo { time: entry.time, label: entry.label.clone() })],
    })
}

/// Takes an operation back -- logged too, with how to put it back again.
fn run_undo(root: &Path, time: u64) -> Result<String, String> {
    let entry = oplog::entries(root, 200).into_iter().find(|e| e.time == time).ok_or("that operation isn't in the log any more")?;
    let head = oplog::rev(root, "HEAD");
    let redo = match &entry.undo {
        Undo::Reset { .. } | Undo::Restore { .. } => Undo::Reset { to: head, soft: false, saved: None },
        Undo::Switch(_) | Undo::Unbranch { back_to: Some(_), .. } => match oplog::current_branch(root) {
            Some(branch) => Undo::Switch(branch),
            None => Undo::Not("HEAD was detached".to_string()),
        },
        Undo::Rename { from, to } => Undo::Rename { from: to.clone(), to: from.clone() },
        Undo::DeleteBranch(name) => Undo::CreateBranches(vec![(name.clone(), oplog::rev(root, name))]),
        Undo::CreateBranches(branches) if branches.len() == 1 => Undo::DeleteBranch(branches[0].0.clone()),
        _ => Undo::Not("redo it by hand".to_string()),
    };
    let label = format!("undo #{}: {}", entry.time, entry.label);
    oplog::logged(root, &label, || oplog::apply(root, &entry.undo), move |_| redo)
}

/// How to take a job back, given how it went.
type UndoFor = Box<dyn FnOnce(&Result<String, String>) -> Undo>;

/// Runs `job`, logged with how to take it back -- worked out before it
/// runs, from what it's about to change.
pub(super) fn run_logged(root: &Path, job: &Job) -> Result<String, String> {
    if let Job::Undo { time, .. } = job {
        return run_undo(root, *time);
    }
    // Where things stood, for the undo -- read before the job only when
    // the job can move HEAD; one that can't has it read while it runs.
    let start = (!keeps_head(job)).then(|| oplog::Start::read(root));
    let (head, branch) = start.as_ref().map(|s| (s.head.clone(), s.branch.clone())).unwrap_or_default();
    let not = |why: &str| -> UndoFor {
        let why = why.to_string();
        Box::new(move |_| Undo::Not(why))
    };
    let fixed = |undo: Undo| -> UndoFor { Box::new(move |_| undo) };
    let undo: UndoFor = match job {
        Job::Stage(_) | Job::Unstage(_) | Job::Apply { target: ApplyTarget::Stage | ApplyTarget::Unstage, .. } => not("stage or unstage it back (s / S)"),
        Job::Apply { patch, target: ApplyTarget::Discard, .. } => fixed(match oplog::save_patch(root, patch) {
            Some(blob) => Undo::ApplyPatch(blob),
            None => Undo::Not("the discarded lines couldn't be saved".to_string()),
        }),
        // Each file as it stands, so bringing it back doesn't depend on
        // what else has changed since. A folder (an untracked one) can't
        // be saved this way, and is said to be gone for good.
        Job::Discard(files) => {
            let blobs: Vec<(String, String)> = files.iter().filter_map(|(p, _)| oplog::save_file(root, p).map(|b| (p.clone(), b))).collect();
            if blobs.is_empty() {
                not("a folder can't be saved before it's deleted")
            } else {
                fixed(Undo::Restore { saved: None, files: blobs })
            }
        }
        // Undoing a commit gives its changes back, staged.
        Job::Commit(..) | Job::FixupNow { .. } | Job::Reset { mode: ResetMode::Soft | ResetMode::Mixed, .. } => fixed(Undo::Reset { to: head, soft: true, saved: None }),
        Job::Reset { mode: ResetMode::Hard, .. } => fixed(Undo::Reset { to: head, soft: false, saved: oplog::save_changes(root) }),
        Job::Pull { .. } | Job::Revert(_) | Job::CherryPick(_) | Job::RebasePlan { .. } => fixed(Undo::Reset { to: head, soft: false, saved: None }),
        Job::Checkout(_) => fixed(match branch {
            Some(branch) => Undo::Switch(branch),
            None => Undo::Reset { to: head, soft: false, saved: None },
        }),
        Job::Push(_) | Job::PushTags(_) => not("a push can't be taken back from here -- push the old commit with --force-with-lease if nobody has pulled it"),
        Job::Fetch => not("a fetch only updates what Fenix knows about the remote"),
        Job::Branch { name, switch, .. } => fixed(Undo::Unbranch { name: name.clone(), back_to: if *switch { branch } else { None } }),
        Job::Rename { old, new } => fixed(Undo::Rename { from: new.clone(), to: old.clone() }),
        Job::DeleteBranches(names) => fixed(Undo::CreateBranches(names.iter().map(|n| (n.clone(), oplog::rev(root, n))).collect())),
        Job::Tag { name, .. } => fixed(Undo::DeleteTag(name.clone())),
        Job::Stash(_) => {
            let root = root.to_path_buf();
            Box::new(move |result| match result {
                Ok(_) => Undo::PopStash(oplog::rev(&root, "stash@{0}")),
                Err(_) => Undo::Not("nothing was stashed".to_string()),
            })
        }
        Job::StashDrop(i) => {
            let message = fenix_git::list_stashes(root).into_iter().find(|s| s.index == *i).map(|s| s.message).unwrap_or_default();
            fixed(Undo::StoreStash { commit: oplog::rev(root, &format!("stash@{{{i}}}")), message })
        }
        Job::StashApply(_) | Job::StashPop(_) => not("the stash went into your files -- discard them to take it back"),
        Job::Continue | Job::Abort | Job::Skip => not("a rebase or merge step -- undo the whole rebase or merge instead"),
        Job::WorktreeAdd { .. } => not("remove the worktree with w d"),
        Job::WorktreeRemove(_) | Job::WorktreePrune => not("add it again with w a"),
        Job::Ignore { pattern, local } => fixed(Undo::Unignore { pattern: pattern.clone(), local: *local }),
        Job::SpinOff { name, from, .. } => fixed(Undo::SpinOff { name: name.clone(), from: from.clone(), was: head }),
        Job::BisectStart { .. } | Job::Bisect(_) => not("a bisect is ended with r a -- that puts you back where it started"),
        Job::BisectReset => not("start it again from the commit menu (B)"),
        Job::PushTag { .. } => not("a push can't be taken back from here -- . on the tag, D, deletes it there"),
        Job::DeleteTag { name, remote: None } => match fenix_git::tag_target(root, name) {
            Some(at) => fixed(Undo::CreateTag { name: name.clone(), at }),
            None => not("the tag wasn't there to delete"),
        },
        Job::DeleteTag { remote: Some(remote), .. } => not(&format!("it's gone from {remote} too -- tag the commit again and push it")),
        Job::Undo { .. } => unreachable!("handled above"),
    };
    match start {
        Some(start) => oplog::logged_from(root, &job.label(), start, || run_job(root, job), undo),
        None => oplog::logged_keeping_head(root, &job.label(), || run_job(root, job), undo),
    }
}

/// Whether `job` leaves HEAD where it is -- so its log entry's "before"
/// can be read while it runs, and its "after" is the same. Its undo
/// mustn't need HEAD or the branch (`run_logged` has neither for it).
fn keeps_head(job: &Job) -> bool {
    matches!(
        job,
        Job::Stage(_)
            | Job::Unstage(_)
            | Job::Apply { .. }
            | Job::Discard(_)
            | Job::Push(_)
            | Job::PushTags(_)
            | Job::Fetch
            | Job::Rename { .. }
            | Job::DeleteBranches(_)
            | Job::Tag { .. }
            | Job::Stash(_)
            | Job::StashApply(_)
            | Job::StashPop(_)
            | Job::StashDrop(_)
            | Job::WorktreeAdd { .. }
            | Job::WorktreeRemove(_)
            | Job::WorktreePrune
            | Job::Ignore { .. }
            | Job::PushTag { .. }
            | Job::DeleteTag { .. }
    )
}

/// What a bisect step said, in a line: the first bad commit when it's
/// found, else how far there is to go.
fn bisect_news(text: &str) -> String {
    let found = fenix_git::bisect_found(text);
    let subject = found.and_then(|f| text.lines().skip_while(|l| l.trim() != f).find(|l| l.starts_with("    ")).map(str::trim));
    match (found, subject) {
        (Some(found), Some(subject)) => format!("{found} -- {subject} · r a ends the bisect"),
        (Some(found), None) => format!("{found} · r a ends the bisect"),
        _ => format!("{} · r g good, r b bad, r s skip", first_line(text)),
    }
}

/// The line of git's output worth showing: the first that isn't a hint.
fn first_line(text: &str) -> String {
    text.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with("hint:")).unwrap_or("").to_string()
}

/// Runs one job, returning what git printed.
fn run_job(root: &Path, job: &Job) -> Result<String, String> {
    let each = |items: &[String], f: &dyn Fn(&str) -> Result<String, String>| -> Result<String, String> {
        let mut out = String::new();
        for item in items {
            out.push_str(&f(item)?);
        }
        Ok(out)
    };
    match job {
        Job::Stage(paths) => each(paths, &|p| fenix_git::stage_file(root, p)),
        Job::Unstage(paths) => each(paths, &|p| fenix_git::unstage_file(root, p)),
        Job::Discard(files) => {
            let mut out = String::new();
            for (path, untracked) in files {
                out.push_str(&fenix_git::discard_file(root, path, *untracked)?);
            }
            Ok(out)
        }
        Job::Apply { patch, target, .. } => fenix_git::apply_patch(root, patch, *target),
        Job::Commit(kind, flags) => fenix_git::commit_with(root, kind, *flags),
        Job::FixupNow { hash, flags } => {
            let mut out = fenix_git::commit_with(root, &CommitKind::Fixup(hash.clone()), *flags)?;
            out.push_str(&fenix_git::autosquash(root, hash)?);
            Ok(out)
        }
        Job::Push(options) => fenix_git::push_with(root, options),
        Job::PushTags(remote) => fenix_git::push_tags(root, remote),
        Job::Pull { rebase: true } => fenix_git::pull_rebase(root),
        Job::Pull { rebase: false } => fenix_git::pull_merge(root),
        Job::Fetch => fenix_git::fetch(root),
        Job::Branch { name, start, switch } => fenix_git::create_branch_at(root, name, start.as_deref(), *switch),
        Job::Rename { old, new } => fenix_git::rename_branch(root, old, new),
        // Force: a branch whose upstream is gone was usually merged by
        // squash, which `-d` can't see -- and the page asked first.
        Job::DeleteBranches(names) => each(names, &|n| fenix_git::delete_branch(root, n, true)),
        Job::Tag { name, at } => fenix_git::tag(root, name, at),
        Job::Stash(options) => fenix_git::stash_with(root, options),
        Job::StashApply(i) => fenix_git::stash_apply(root, *i),
        Job::StashPop(i) => fenix_git::stash_pop(root, *i),
        Job::StashDrop(i) => fenix_git::stash_drop(root, *i),
        Job::Revert(hash) => fenix_git::revert(root, hash),
        Job::CherryPick(hash) => fenix_git::cherry_pick(root, hash),
        Job::Checkout(hash) => fenix_git::checkout_detached(root, hash),
        Job::Reset { target, mode } => fenix_git::reset(root, target, *mode),
        Job::Continue => match fenix_git::in_progress(root) {
            Some(fenix_git::InProgress::Rebase { .. }) => fenix_git::rebase_continue(root),
            Some(fenix_git::InProgress::Merge) => fenix_git::commit(root, &fenix_git::merge_message(root).unwrap_or_else(|| "Merge".to_string())),
            Some(op) => Err(format!("{} can't be continued from here -- finish it with git", op.label())),
            None => Err("nothing in progress to continue".to_string()),
        },
        Job::Abort => match fenix_git::in_progress(root) {
            Some(fenix_git::InProgress::Rebase { .. }) => fenix_git::rebase_abort(root),
            Some(fenix_git::InProgress::Merge) => fenix_git::merge_abort(root),
            Some(fenix_git::InProgress::Bisect) => fenix_git::bisect_reset(root),
            Some(op) => Err(format!("{} can't be aborted from here -- finish it with git", op.label())),
            None => Err("nothing in progress to abort".to_string()),
        },
        Job::Skip => fenix_git::rebase_skip(root),
        Job::Undo { time, .. } => run_undo(root, *time),
        Job::RebasePlan { base, plan } => fenix_git::rebase_interactive(root, base.as_deref(), plan),
        Job::WorktreeAdd { branch, path } => fenix_git::add_worktree(root, path, branch, None),
        Job::WorktreeRemove(path) => fenix_git::remove_worktree(root, path),
        Job::WorktreePrune => fenix_git::prune_worktrees(root),
        Job::Ignore { pattern, local } => fenix_git::ignore(root, pattern, *local),
        Job::SpinOff { name, from, upstream } => fenix_git::spin_off(root, name, from, upstream),
        Job::BisectStart { good } => fenix_git::bisect_start(root, "HEAD", good),
        Job::Bisect(mark) => fenix_git::bisect_mark(root, *mark),
        Job::BisectReset => fenix_git::bisect_reset(root),
        Job::PushTag { remote, name } => fenix_git::push_tag(root, remote, name),
        Job::DeleteTag { name, remote } => {
            let mut out = fenix_git::delete_tag(root, name)?;
            if let Some(remote) = remote {
                out.push_str(&fenix_git::delete_remote_tag(root, remote, name)?);
            }
            Ok(out)
        }
    }
}

impl App {
    /// `SPC g g`: the Git status page, or the seven-pane panel when
    /// `[git] layout = panes`.
    pub(crate) fn open_git(&mut self) {
        if self.config.git_layout.as_deref() == Some("panes") {
            self.open_git_panel();
        } else {
            self.open_git_status();
        }
    }

    /// Opens the status page for the repository the focused buffer is
    /// in -- the one already open for it, or a new one.
    pub(crate) fn open_git_status(&mut self) {
        // The focused file's own folder first: the project root can be a
        // workspace's, or a relative fallback, neither of which says which
        // repository this file is in.
        let start = match self.open().buffer.path() {
            Some(path) if self.focused_git_page_root().is_none() => path.parent().map(Path::to_path_buf).unwrap_or_else(|| self.git_action_repo_root()),
            _ => self.git_action_repo_root(),
        };
        let start = std::fs::canonicalize(&start).map(fenix_lsp::normalize).unwrap_or(start);
        // A file from outside any repository (one left open after a
        // project switch): the project's repository instead.
        let project = self.git_action_repo_root();
        let project = std::fs::canonicalize(&project).map(fenix_lsp::normalize).unwrap_or(project);
        let Some(root) = fenix_project::vcs::repository_root(&start).or_else(|| fenix_project::vcs::repository_root(&project)) else {
            if start == project {
                self.set_error(format!("{} isn't in a git repository", readable_path(&start)));
            } else {
                self.set_error(format!("neither {} nor the project, {}, is in a git repository", readable_path(&start), readable_path(&project)));
            }
            return;
        };
        self.open_git_status_at(root);
    }

    /// The status page for the repository at `root`: the one already
    /// open for it, or a new one.
    pub(crate) fn open_git_status_at(&mut self, root: PathBuf) {
        let root = fenix_lsp::normalize(root);
        let id = match self.find_page(|m| matches!(m, PageModel::Git(g) if g.root == root)) {
            Some(id) => {
                self.show_page(id);
                id
            }
            None => self.open_page(PageModel::Git(Box::new(GitStatus::new(root)))),
        };
        self.git_page_refresh(id);
        self.code_forge_branch(id);
    }

    /// Pull requests are a forge extension's: a word that there's none
    /// here to open one with -- none installed, or none that serves this
    /// repository's `origin`.
    fn no_forge(&mut self) {
        if self.wasm.installed.iter().any(|e| !e.manifest.contributes.forges.is_empty()) {
            self.set_error("this repository's origin isn't on a forge an extension serves -- git remote add origin <url>, or set the GitLab server in SPC , (Forges)");
        } else {
            self.set_error("pull requests come with the Review extension (fenix.review): SPC h x installs it");
        }
    }

    /// `SPC g z`: the status page, open on its operation log.
    pub(crate) fn open_git_operations(&mut self) {
        self.open_git_status();
        let id = self.focused_buffer_id();
        if let Some(g) = self.git_page(id) {
            if g.snap.is_some() && !g.loading {
                g.show_operations();
            } else {
                g.reveal_operations = true;
            }
        }
    }

    fn git_page(&mut self, id: BufferId) -> Option<&mut GitStatus> {
        match self.pages.get_mut(&id).map(|s| {
            s.stale = true;
            &mut s.model
        }) {
            Some(PageModel::Git(g)) => Some(g),
            _ => None,
        }
    }

    /// The repository of the Git page in the focused pane, if that's
    /// what's focused -- what every Git action targets from there.
    pub(super) fn focused_git_page_root(&self) -> Option<PathBuf> {
        match self.pages.get(&self.focused_buffer_id()).map(|s| &s.model) {
            Some(PageModel::Git(g)) => Some(g.root.clone()),
            _ => None,
        }
    }

    /// Reads the repository again for page `id`, and the diffs it has
    /// open.
    pub(super) fn git_page_refresh(&mut self, id: BufferId) {
        let Some(root) = self.git_page(id).map(|g| g.root.clone()) else { return };
        let fallback = self.config.git_base_branch.clone();
        let Some(g) = self.git_page(id) else { return };
        let read = g.begin_read();
        let expanded = g.expanded_files();
        self.page_spawn(move |send| {
            // The project's settings are read here, not on the UI thread.
            let base = super::settings_host::base_branch_in(&root, fallback);
            let snapshot = read_snapshot(&root, base.as_deref(), |status, files| {
                send(PageEvent::GitFiles { buffer: id, read, status: status.clone(), files: files.to_vec() });
            });
            send(PageEvent::GitSnapshot { buffer: id, read, snapshot: Box::new(snapshot) });
            // The open diffs side by side too.
            std::thread::scope(|s| {
                for (section, path) in expanded {
                    let (root, send) = (&root, &send);
                    s.spawn(move || {
                        let diff = read_diff(root, section, &path);
                        send(PageEvent::GitDiff { buffer: id, section, path, diff });
                    });
                }
            });
        });
    }

    /// Refreshes every Git page -- after an operation (`timed` false),
    /// or on the disk poll's tick, when only the visible ones that
    /// aren't already reading or running something are.
    pub(super) fn refresh_git_pages(&mut self, timed: bool) {
        self.refresh_chrome_git();
        if timed {
            self.auto_fetch();
            self.refresh_stale_blames();
        } else {
            self.refresh_git_logs();
            self.refresh_git_compares();
        }
        let visible: Vec<BufferId> = self.windows().windows().iter().filter_map(|p| self.windows().content(*p).copied()).collect();
        let ids: Vec<BufferId> = self
            .pages
            .iter()
            .filter_map(|(id, s)| match &s.model {
                PageModel::Git(g) if !timed || (visible.contains(id) && !g.loading && g.busy.is_none()) => Some(*id),
                _ => None,
            })
            .collect();
        for id in ids {
            self.git_page_refresh(id);
        }
    }

    pub(super) fn git_page_action(&mut self, id: BufferId, action: Action) {
        let Some(root) = self.git_page(id).map(|g| g.root.clone()) else { return };
        match action {
            Action::None => {}
            Action::Refresh => {
                self.git_page_refresh(id);
                self.code_forge_branch(id);
            }
            Action::LoadDiff { section, path } => {
                self.page_spawn(move |send| {
                    let diff = read_diff(&root, section, &path);
                    send(PageEvent::GitDiff { buffer: id, section, path, diff });
                });
            }
            Action::LoadStash(index) => {
                self.page_spawn(move |send| {
                    let view = read_stash(&root, index);
                    send(PageEvent::GitStash { buffer: id, index, view });
                });
            }
            Action::Close => self.close_page(id),
            Action::OpenFile { path, line } => {
                let full = root.join(&path);
                if !full.is_file() {
                    self.set_error(format!("{path} isn't a file on disk"));
                    return;
                }
                self.open_file_from_picker(&full);
                if let Some(line) = line {
                    self.jump_to_grep_match(&fenix_project::GrepMatch { path: full, line, col: 1, text: String::new() });
                }
            }
            // A merge finished with git's prepared message, in the
            // composer to be edited first, as `git commit` would.
            Action::Run(Job::Continue) if fenix_git::in_progress(&root) == Some(fenix_git::InProgress::Merge) => {
                let message = fenix_git::merge_message(&root).unwrap_or_else(|| "Merge".to_string());
                let compose = crate::git_status::Compose::New(Default::default());
                self.open_compose_seeded(ComposePurpose::GitCommit { repo_root: root, compose }, &message);
            }
            Action::Run(job) => self.git_page_run(id, job),
            Action::Compose(compose) => {
                let seed = match compose {
                    Compose::New(_) => String::new(),
                    Compose::Amend(_) | Compose::Reword(_) => fenix_git::commit_message(&root, "HEAD").unwrap_or_default(),
                };
                self.open_compose_seeded(ComposePurpose::GitCommit { repo_root: root, compose }, &seed);
            }
            Action::Pick(PickRef::Switch) => self.start_switch_picker(),
            Action::Pick(PickRef::Merge) => self.start_merge_picker(),
            Action::Pick(PickRef::Rebase) => self.start_rebase_picker(),
            Action::OpenHistory => self.open_history_view(),
            Action::OpenCompare => self.start_compare_picker(),
            Action::OpenMergeView => self.open_merge_view(),
            Action::Copy(text) => {
                if let Some(clipboard) = &mut self.clipboard {
                    let _ = clipboard.set_text(text.clone());
                }
                if let Some(g) = self.git_page(id) {
                    g.message = Some((format!("copied {}", crate::page::fit(&text, 60)), false));
                }
            }
            Action::PlanUndo(time) => {
                self.page_spawn(move |send| {
                    let confirm = plan_undo(&root, time);
                    send(PageEvent::GitConfirm { buffer: id, confirm });
                });
            }
            Action::Rebase(from) => self.open_rebase(from),
            Action::OpenWorktree(path) => {
                if !path.is_dir() {
                    self.set_error(format!("{} isn't there any more -- w p prunes it", path.display()));
                    return;
                }
                self.open_project(path, None, false);
            }
            Action::PullRequest => {
                let number = match self.git_page(id).and_then(|g| g.request.clone()) {
                    Some(Some(line)) => Some(line.number),
                    _ => None,
                };
                // A code extension that's this repository's forge.
                if !self.code_forge_open(&root, "forge.open", number) {
                    self.no_forge();
                }
            }
            Action::Reviews => {
                if !self.code_forge_open(&root, "forge.reviews", None) {
                    self.no_forge();
                }
            }
            Action::ShowOutput => {
                let Some(g) = self.git_page(id) else { return };
                let text = if g.output.is_empty() { "(nothing has run yet)".to_string() } else { g.output.join("\n") };
                let buffer = self.buffers.open_text_view(&text);
                self.open_buffer_in_focused_pane(buffer);
            }
        }
    }

    /// Runs `job` for page `id` off the UI thread, one at a time: asked
    /// for while another runs, it runs next. A stage or unstage shows on
    /// the page at once either way.
    fn git_page_run(&mut self, id: BufferId, job: Job) {
        let Some(g) = self.git_page(id) else { return };
        let number = g.next_job(&job);
        if g.busy.is_some() {
            g.message = Some((format!("next: {}", job.label()), false));
            g.queue.push_back((number, job));
            return;
        }
        g.message = None;
        self.git_page_start(id, number, job);
    }

    /// Starts operation `number` for page `id`.
    fn git_page_start(&mut self, id: BufferId, number: u64, job: Job) {
        let Some(g) = self.git_page(id) else { return };
        let label = job.label();
        g.busy = Some(label.clone());
        g.running = Some(number);
        g.open_after = match &job {
            Job::WorktreeAdd { path, .. } => Some(path.clone()),
            _ => None,
        };
        let root = g.root.clone();
        self.page_spawn(move |send| {
            let result = run_logged(&root, &job);
            send(PageEvent::GitDone { buffer: id, label, result });
        });
    }

    /// A message written in the compose buffer, committed the way the
    /// page's commit menu asked.
    pub(super) fn git_page_commit(&mut self, root: PathBuf, compose: Compose, body: String) {
        let (kind, flags) = match compose {
            Compose::New(flags) => (CommitKind::New(body.clone()), flags),
            Compose::Amend(flags) => (CommitKind::Amend(body.clone()), flags),
            Compose::Reword(flags) => (CommitKind::Reword(body.clone()), flags),
        };
        let (label, verb) = match &kind {
            CommitKind::Amend(_) => ("amend", "amended"),
            CommitKind::Reword(_) => ("reword", "reworded"),
            _ => ("commit", "committed"),
        };
        self.git_commit_in_background(root, verb, body, move |root, body| {
            let start = oplog::Start::read(root);
            let head = start.head.clone();
            oplog::logged_from(root, &format!("{label}: {}", body.lines().next().unwrap_or_default()), start, || fenix_git::commit_with(root, &kind, flags), move |_| {
                Undo::Reset { to: head, soft: true, saved: None }
            })
        });
    }

    /// Commits the compose buffer's message with `commit`, off the UI
    /// thread: a pre-commit hook or signing can take seconds, and the
    /// editor isn't held up meanwhile. The compose pane stays open until
    /// it's done -- closed when it worked, kept with the message when it
    /// didn't.
    pub(super) fn git_commit_in_background(&mut self, root: PathBuf, verb: &'static str, body: String, commit: impl FnOnce(&Path, &str) -> Result<String, String> + Send + 'static) {
        let Some(compose) = self.compose.as_mut() else { return };
        if compose.committing {
            self.set_message("still committing -- a moment".to_string());
            return;
        }
        compose.committing = true;
        let buffer = compose.buffer;
        self.set_message("committing…".to_string());
        let summary = body.lines().next().unwrap_or_default().to_string();
        self.page_spawn(move |send| {
            let result = commit(&root, &body);
            send(PageEvent::GitCommitted { compose: buffer, verb, summary, result });
        });
    }

    /// A commit `git_commit_in_background` ran, finished.
    pub(super) fn apply_git_committed(&mut self, compose: BufferId, verb: &'static str, summary: String, result: Result<String, String>) {
        // Still the compose pane it was written in (not closed meanwhile,
        // or another opened since)?
        let ours = self.compose.as_ref().is_some_and(|c| c.buffer == compose);
        if let Some(c) = self.compose.as_mut().filter(|_| ours) {
            c.committing = false;
        }
        match result {
            Ok(_) => {
                if ours {
                    self.close_compose();
                }
                self.set_message(format!("{verb}: {summary}"));
                self.git_refresh_all_views();
            }
            // The draft stays: a hook that rejected the message is fixed
            // in the message.
            Err(err) => self.set_error(format!("commit failed: {} -- the message is still here", first_line(&err))),
        }
        self.wake_caret();
    }

    pub(super) fn apply_git_page_event(&mut self, event: PageEvent) {
        match event {
            PageEvent::GitSnapshot { buffer, read, snapshot } => {
                if let Some(g) = self.git_page(buffer).and_then(|g| g.take_read(read).then_some(g)) {
                    g.set_snapshot(*snapshot);
                }
            }
            PageEvent::GitFiles { buffer, read, status, files } => {
                if let Some(g) = self.git_page(buffer).and_then(|g| g.take_read(read).then_some(g)) {
                    g.set_files(status, files);
                }
            }
            PageEvent::GitDiff { buffer, section, path, diff } => {
                if let Some(g) = self.git_page(buffer) {
                    g.set_diff(section, path, diff);
                }
            }
            PageEvent::GitStash { buffer, index, view } => {
                if let Some(g) = self.git_page(buffer) {
                    g.set_stash(index, view);
                }
            }
            PageEvent::GitDone { buffer, label, result } => {
                let Some(g) = self.git_page(buffer) else { return };
                g.busy = None;
                let (text, failed) = match &result {
                    Ok(out) => (out.clone(), false),
                    Err(err) => (err.clone(), true),
                };
                if let Some(number) = g.running.take() {
                    g.job_finished(number, !failed);
                }
                // Only a failure can have stopped a rebase or merge
                // halfway: what succeeded needn't ask.
                let stopped = if failed { fenix_git::in_progress(&g.root).map(|op| op.label()) } else { None };
                g.output = std::iter::once(format!("$ {label}")).chain(text.lines().map(str::to_string)).collect();
                // A new worktree opens as its own workspace.
                let opened = g.open_after.take().filter(|_| !failed);
                g.message = Some(match (failed, stopped) {
                    (true, Some(op)) => (format!("{label} stopped: {op} -- resolve the conflicts (r x), then r c"), true),
                    (true, None) => (format!("{label} failed: {}  ($ shows everything)", first_line(&text)), true),
                    (false, _) if label.starts_with("push ") && matches!(g.request, Some(None)) => (format!("{label} ✓ · o opens a pull request"), false),
                    // What a bisect says is the point: how many steps are
                    // left, or which commit is the first bad one.
                    (false, _) if label.starts_with("bisect") && !first_line(&text).is_empty() => (bisect_news(&text), false),
                    (false, _) => (format!("{label} ✓"), false),
                });
                let pushed = !failed && label.starts_with("push ");
                let next = g.queue.pop_front();
                if let Some((number, job)) = next {
                    self.git_page_start(buffer, number, job);
                }
                self.git_refresh_all_views();
                if pushed {
                    self.code_forge_branch(buffer);
                }
                if let Some(path) = opened {
                    self.open_project(path, None, false);
                }
            }
            PageEvent::GitConfirm { buffer, confirm } => {
                let Some(g) = self.git_page(buffer) else { return };
                match confirm {
                    Ok(confirm) => g.confirm = Some(confirm),
                    Err(why) => g.message = Some((why, true)),
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git_status::Row;
    use std::process::Command;

    /// A repository with one commit on `main` and a bare `origin`,
    /// removed when dropped.
    struct Repo {
        dir: PathBuf,
        remote: PathBuf,
    }

    impl Repo {
        fn new(name: &str) -> Self {
            let base = std::env::temp_dir().join(format!("fenix-git-page-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&base);
            let (dir, remote) = (base.join("work"), base.join("origin.git"));
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::create_dir_all(&remote).unwrap();
            let dir = fenix_lsp::normalize(std::fs::canonicalize(&dir).unwrap());
            let repo = Repo { dir, remote };
            git(&repo.remote, &["init", "-q", "--bare"]);
            git(&repo.dir, &["init", "-q", "-b", "main"]);
            git(&repo.dir, &["config", "user.email", "t@example.com"]);
            git(&repo.dir, &["config", "user.name", "T"]);
            git(&repo.dir, &["config", "core.autocrlf", "false"]);
            git(&repo.dir, &["remote", "add", "origin", repo.remote.to_str().unwrap()]);
            repo.write("a.txt", "one\ntwo\nthree\n");
            git(&repo.dir, &["add", "."]);
            git(&repo.dir, &["commit", "-q", "-m", "first"]);
            repo
        }

        fn write(&self, name: &str, text: &str) -> PathBuf {
            let path = self.dir.join(name);
            std::fs::write(&path, text).unwrap();
            path
        }

        fn git(&self, args: &[&str]) -> String {
            git(&self.dir, args)
        }
    }

    impl Drop for Repo {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(self.dir.parent().unwrap());
        }
    }

    fn git(dir: &Path, args: &[&str]) -> String {
        let out = Command::new("git").current_dir(dir).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).trim_end().to_string()
    }

    /// An app with a file of `repo` open and its status page showing.
    fn app_on(repo: &Repo, file: &str) -> App {
        let mut app = App::with_file(Some(repo.dir.join(file).to_string_lossy().into_owned()));
        app.open_git_status();
        app
    }

    fn page_mut(app: &mut App) -> &mut GitStatus {
        let id = app.focused_buffer_id();
        match app.pages.get_mut(&id).map(|s| &mut s.model) {
            Some(PageModel::Git(g)) => g,
            _ => panic!("the git page isn't focused"),
        }
    }

    fn press(app: &mut App, keys: &str) {
        for c in keys.chars() {
            let key = match c {
                '\n' => KeyPress::named(FenixNamedKey::Enter),
                '\t' => KeyPress::named(FenixNamedKey::Tab),
                c => KeyPress::char(c),
            };
            assert!(app.page_key(key), "the page claims {c:?}");
        }
    }

    /// The page's text, and its popup's when one is open.
    fn text(app: &mut App) -> String {
        let (id, pane) = (app.focused_buffer_id(), app.focused_pane_id());
        app.ensure_page_layout(id, pane, 120);
        app.pages.get(&id).map(|s| s.page.all_text()).unwrap_or_default()
    }

    /// Puts the page's cursor on the first row matching `is`.
    fn goto(app: &mut App, is: impl Fn(&Row) -> bool) {
        let g = page_mut(app);
        g.cursor = g.rows().iter().position(is).expect("no such row");
    }

    #[test]
    fn the_page_opens_on_the_repository_and_stages_a_file() {
        let repo = Repo::new("stage");
        repo.write("a.txt", "one\nTWO\nthree\n");
        let mut app = app_on(&repo, "a.txt");
        let shown = text(&mut app);
        assert!(shown.contains(" main ") && shown.contains("last commit “first”") && shown.contains("UNSTAGED  1") && shown.contains("a.txt"), "{shown}");
        assert!(shown.contains("origin/main") && shown.contains("not pushed yet"), "{shown}");
        goto(&mut app, |r| matches!(r, Row::File { path, .. } if path == "a.txt"));
        press(&mut app, "s");
        assert_eq!(repo.git(&["diff", "--cached", "--name-only"]), "a.txt");
        let shown = text(&mut app);
        assert!(shown.contains("STAGED  1") && !shown.contains("UNSTAGED"), "the page read the tree again:\n{shown}");
        assert!(shown.contains("stage a.txt ✓"), "{shown}");
    }

    /// `SPC g g` with a file from outside any repository in front: the
    /// project's repository, not nothing.
    /// A remote project's repository: the page is on it, its `git` runs
    /// on that machine (a folder here, in the test), and a file staged
    /// there is staged.
    #[test]
    fn a_remote_projects_repository_opens_and_stages_a_file_there() {
        let repo = Repo::new("remote");
        repo.write("a.txt", "one\nTWO\nthree\n");
        let machine = fenix_vfs::testing::Folder::mount("git-page-box", repo.dir.parent().unwrap());
        let root = fenix_vfs::remote("git-page-box", "/work");
        let mut app = App::with_file(None);
        app.open_project(root.clone(), Some(fenix_vfs::remote("git-page-box", "/work/a.txt")), false);
        app.open_git_status();
        let said = app.modeline_pieces().1;
        assert_eq!(page_mut(&mut app).root, root, "{said}");
        let shown = text(&mut app);
        assert!(shown.contains(" main ") && shown.contains("UNSTAGED  1") && shown.contains("a.txt"), "{shown}");
        goto(&mut app, |r| matches!(r, Row::File { path, .. } if path == "a.txt"));
        press(&mut app, "s");
        assert_eq!(repo.git(&["diff", "--cached", "--name-only"]), "a.txt");
        assert!(machine.calls.lock().unwrap().iter().any(|path| path.starts_with("/work")), "asked of the machine");
        fenix_vfs::unmount("git-page-box");
    }

    #[test]
    fn a_file_outside_any_repository_opens_the_project_s() {
        let repo = Repo::new("outside");
        let elsewhere = std::env::temp_dir().join(format!("fenix-git-page-elsewhere-{}", std::process::id()));
        std::fs::create_dir_all(&elsewhere).unwrap();
        let file = elsewhere.join("notes.txt");
        std::fs::write(&file, "x\n").unwrap();
        let mut app = App::with_file(Some(file.to_string_lossy().into_owned()));
        app.project_root = Some(repo.dir.clone());
        app.open_git_status();
        let said = app.modeline_pieces().1;
        assert_eq!(page_mut(&mut app).root, repo.dir, "{said}");
        let _ = std::fs::remove_dir_all(&elsewhere);
    }

    #[test]
    fn lines_selected_in_an_inline_diff_are_staged_alone() {
        let repo = Repo::new("lines");
        repo.write("a.txt", "one\nTWO\nextra\nthree\n");
        let mut app = app_on(&repo, "a.txt");
        goto(&mut app, |r| matches!(r, Row::File { .. }));
        press(&mut app, "\t");
        assert!(text(&mut app).contains("+extra"), "the diff opened inline");
        goto(&mut app, |r| matches!(r, Row::Line { line: 3, .. }));
        press(&mut app, "s");
        assert_eq!(repo.git(&["show", ":a.txt"]), "one\ntwo\nextra\nthree", "only +extra went in");
        assert!(text(&mut app).contains("stage 1 line of a.txt ✓"));
    }

    #[test]
    fn c_c_commits_what_the_compose_buffer_says() {
        let repo = Repo::new("commit");
        repo.write("b.txt", "new\n");
        repo.git(&["add", "b.txt"]);
        let mut app = app_on(&repo, "a.txt");
        press(&mut app, "cc");
        let compose = app.compose.as_ref().expect("the message editor opened").buffer;
        if let Some(ob) = app.buffers.get_mut(compose) {
            let mut c = Cursor::at_start();
            ob.buffer.replace_range(&mut c, 0, 0, "Add b\n\nBecause.");
        }
        app.compose_submit();
        assert_eq!(repo.git(&["log", "-1", "--format=%B"]), "Add b\n\nBecause.");
        assert!(app.compose.is_none());
        assert!(!text(&mut app).contains("STAGED"), "the page caught up");
    }

    /// Keys pressed while an operation runs are queued, not refused:
    /// each file shows as staged at once, and they're all staged in turn.
    #[test]
    fn stages_asked_for_while_another_runs_are_shown_at_once_and_run_in_turn() {
        let repo = Repo::new("queue");
        repo.write("a.txt", "one\nTWO\nthree\n");
        repo.write("b.txt", "new\n");
        let mut app = app_on(&repo, "a.txt");
        // Something's running (in the app, off the UI thread).
        page_mut(&mut app).busy = Some("fetch".to_string());
        goto(&mut app, |r| matches!(r, Row::File { path, .. } if path == "a.txt"));
        press(&mut app, "s");
        goto(&mut app, |r| matches!(r, Row::File { path, .. } if path == "b.txt"));
        press(&mut app, "s");
        let shown = text(&mut app);
        assert!(shown.contains("STAGED  2") && !shown.contains("UNSTAGED") && !shown.contains("UNTRACKED"), "both staged on the page at once:\n{shown}");
        assert!(shown.contains("… fetch  · then 2 more"), "{shown}");
        assert_eq!(repo.git(&["diff", "--cached", "--name-only"]), "", "git hasn't run them yet");
        assert_eq!(page_mut(&mut app).queue.len(), 2);

        // The running one finishes: the queued ones run, in order.
        let id = app.focused_buffer_id();
        app.apply_git_page_event(PageEvent::GitDone { buffer: id, label: "fetch".to_string(), result: Ok(String::new()) });
        assert_eq!(repo.git(&["diff", "--cached", "--name-only"]), "a.txt\nb.txt");
        let g = page_mut(&mut app);
        assert!(g.queue.is_empty() && g.busy.is_none());
        let shown = text(&mut app);
        assert!(shown.contains("STAGED  2") && shown.contains("stage b.txt ✓"), "{shown}");
    }

    /// A commit runs off the UI thread; `Enter` again while it does
    /// doesn't commit twice.
    #[test]
    fn a_commit_running_isn_t_sent_again() {
        let repo = Repo::new("commit_once");
        repo.write("b.txt", "new\n");
        repo.git(&["add", "b.txt"]);
        let mut app = app_on(&repo, "a.txt");
        press(&mut app, "cc");
        let compose = app.compose.as_ref().expect("the message editor opened").buffer;
        if let Some(ob) = app.buffers.get_mut(compose) {
            let mut c = Cursor::at_start();
            ob.buffer.replace_range(&mut c, 0, 0, "Add b");
        }
        app.compose.as_mut().unwrap().committing = true;
        app.compose_submit();
        assert_eq!(repo.git(&["log", "--format=%s"]), "first", "not committed again");
        assert!(app.compose.is_some());
        app.compose.as_mut().unwrap().committing = false;
        app.compose_submit();
        assert_eq!(repo.git(&["log", "-1", "--format=%s"]), "Add b");
        assert!(app.compose.is_none());
        let entry = &fenix_git::oplog::entries(&repo.dir, 1)[0];
        assert!(entry.label.starts_with("commit: Add b") && entry.before != entry.after && entry.undo.possible(), "{entry:?}");
    }

    /// `Tab` on a new file shows what's in it; `s` on any of it stages
    /// the whole file.
    #[test]
    fn a_new_file_opens_to_its_contents_and_stages_whole() {
        let repo = Repo::new("untracked_preview");
        repo.write("new.txt", "first line\nsecond line\n");
        std::fs::create_dir_all(repo.dir.join("notes")).unwrap();
        repo.write("notes/x.md", "x\n");
        repo.write("notes/y.md", "y\n");
        let mut app = app_on(&repo, "a.txt");
        goto(&mut app, |r| matches!(r, Row::File { section: Section::Untracked, path } if path == "new.txt"));
        press(&mut app, "\t");
        let shown = text(&mut app);
        assert!(shown.contains("+first line") && shown.contains("+second line"), "{shown}");
        goto(&mut app, |r| matches!(r, Row::File { section: Section::Untracked, path } if path == "notes/"));
        press(&mut app, "\t");
        assert!(text(&mut app).contains("2 new files: x.md, y.md"), "{}", text(&mut app));
        goto(&mut app, |r| matches!(r, Row::Line { section: Section::Untracked, path, line: 1, .. } if path == "new.txt"));
        press(&mut app, "s");
        assert_eq!(repo.git(&["diff", "--cached", "--name-only"]), "new.txt");
    }

    /// `Tab` on a stash shows its files, and a file its diff -- to look
    /// at, not to stage from.
    #[test]
    fn a_stash_opens_to_its_files_and_their_diffs() {
        let repo = Repo::new("stash_preview");
        repo.write("a.txt", "one\nSTASHED\nthree\n");
        repo.write("new.txt", "untracked too\n");
        repo.git(&["stash", "push", "-q", "--include-untracked", "-m", "half done"]);
        let mut app = app_on(&repo, "a.txt");
        page_mut(&mut app).folded.clear();
        goto(&mut app, |r| *r == Row::Stash(0));
        press(&mut app, "\t");
        let shown = text(&mut app);
        assert!(shown.contains("a.txt") && shown.contains("new.txt"), "its files, untracked one included:\n{shown}");
        goto(&mut app, |r| matches!(r, Row::StashFile { path, .. } if path == "a.txt"));
        press(&mut app, "\t");
        let shown = text(&mut app);
        assert!(shown.contains("+STASHED") && shown.contains("-two"), "{shown}");
        goto(&mut app, |r| matches!(r, Row::Line { section: Section::Stashes, .. }));
        press(&mut app, "s");
        assert!(text(&mut app).contains("a stash's contents are only shown here"), "{}", text(&mut app));
        assert_eq!(repo.git(&["diff", "--cached", "--name-only"]), "", "nothing staged");
    }

    #[test]
    fn i_ignores_an_untracked_file_and_u_takes_it_back() {
        let repo = Repo::new("ignore");
        repo.write("build.log", "noise\n");
        let mut app = app_on(&repo, "a.txt");
        goto(&mut app, |r| matches!(r, Row::File { section: Section::Untracked, path } if path == "build.log"));
        press(&mut app, "i");
        assert!(text(&mut app).contains("*.log"), "every one of its kind offered:\n{}", text(&mut app));
        press(&mut app, "i");
        assert_eq!(std::fs::read_to_string(repo.dir.join(".gitignore")).unwrap(), "/build.log\n");
        let shown = text(&mut app);
        assert!(!shown.contains("build.log") || shown.contains("ignore /build.log ✓"), "{shown}");
        press(&mut app, "Uy");
        assert_eq!(std::fs::read_to_string(repo.dir.join(".gitignore")).unwrap(), "");
    }

    /// Committed on main by mistake: `b s` moves it to a new branch and
    /// puts main back where origin has it.
    #[test]
    fn unpushed_commits_spin_off_onto_a_new_branch() {
        let repo = Repo::new("spin_off");
        repo.git(&["push", "-q", "-u", "origin", "main"]);
        repo.write("a.txt", "one\noops\nthree\n");
        repo.git(&["commit", "-q", "-am", "meant for a branch"]);
        let oops = repo.git(&["rev-parse", "HEAD"]);
        let mut app = app_on(&repo, "a.txt");
        press(&mut app, "bs");
        let id = app.focused_buffer_id();
        if let Some(PageModel::Git(g)) = app.pages.get_mut(&id).map(|s| &mut s.model) {
            g.type_text("feature");
        }
        press(&mut app, "\n");
        assert_eq!(repo.git(&["rev-parse", "--abbrev-ref", "HEAD"]), "feature");
        assert_eq!(repo.git(&["rev-parse", "feature"]), oops);
        assert_eq!(repo.git(&["rev-parse", "main"]), repo.git(&["rev-parse", "origin/main"]));
        press(&mut app, "Uy");
        assert_eq!(repo.git(&["rev-parse", "--abbrev-ref", "HEAD"]), "main");
        assert_eq!(repo.git(&["rev-parse", "main"]), oops, "undone");
    }

    #[test]
    fn a_bisect_starts_from_a_commit_and_is_driven_from_the_rebase_menu() {
        let repo = Repo::new("bisect");
        for step in ["two", "three", "four"] {
            repo.write("a.txt", &format!("{step}\n"));
            repo.git(&["commit", "-q", "-am", step]);
        }
        let first = repo.git(&["rev-list", "--max-parents=0", "HEAD"]);
        let mut app = app_on(&repo, "a.txt");
        page_mut(&mut app).folded.clear();
        goto(&mut app, |r| matches!(r, Row::Commit { hash, section: Section::Recent } if *hash == first));
        press(&mut app, "\nB");
        assert!(repo.dir.join(".git/BISECT_LOG").exists(), "bisecting");
        let shown = text(&mut app);
        assert!(shown.contains("BISECTING  r g good · r b bad · r s skip · r a end"), "the banner's keys are the bisect's:\n{shown}");
        assert!(shown.contains("Bisecting:"), "how far there is to go:\n{shown}");
        press(&mut app, "r");
        assert!(text(&mut app).contains("end the bisect"), "{}", text(&mut app));
        press(&mut app, "a");
        assert!(!repo.dir.join(".git/BISECT_LOG").exists(), "ended");
        assert_eq!(repo.git(&["rev-parse", "--abbrev-ref", "HEAD"]), "main");
    }

    /// Older git says `is the first bad commit`, newer `is the first
    /// 'bad' commit`: either way the page names it, with its subject.
    #[test]
    fn the_bisect_s_end_is_named_in_either_git_s_words() {
        for verdict in ["is the first bad commit", "is the first 'bad' commit"] {
            let out = format!("5df0e79 {verdict}\ncommit 5df0e79\nAuthor: T <t@example.com>\n\n    step 2\n\n a.txt | 2 +-\n");
            assert_eq!(bisect_news(&out), format!("5df0e79 {verdict} -- step 2 · r a ends the bisect"));
        }
        assert!(bisect_news("Bisecting: 2 revisions left to test after this (roughly 1 step)\n[abc] x\n").ends_with("r g good, r b bad, r s skip"));
    }

    #[test]
    fn a_tag_is_listed_pushed_and_deleted_and_comes_back_with_u() {
        let repo = Repo::new("tags");
        repo.git(&["tag", "v1"]);
        let mut app = app_on(&repo, "a.txt");
        page_mut(&mut app).folded.clear();
        assert!(text(&mut app).contains("TAGS"), "{}", text(&mut app));
        goto(&mut app, |r| *r == Row::Tag("v1".into()));
        press(&mut app, ".p");
        assert_eq!(repo.git(&["ls-remote", "--tags", "origin"]).lines().count(), 1, "pushed");
        goto(&mut app, |r| *r == Row::Tag("v1".into()));
        press(&mut app, "dy");
        assert_eq!(repo.git(&["tag"]), "");
        press(&mut app, "Uy");
        assert_eq!(repo.git(&["tag"]), "v1", "back");
    }

    #[test]
    fn amend_starts_from_the_last_message() {
        let repo = Repo::new("amend");
        let mut app = app_on(&repo, "a.txt");
        press(&mut app, "ca");
        let compose = app.compose.as_ref().unwrap().buffer;
        assert_eq!(app.buffers.get(compose).unwrap().buffer.text(), "first");
        assert!(app.compose.as_ref().unwrap().purpose.title().starts_with("Amend"));
    }

    #[test]
    fn the_first_push_sets_the_upstream() {
        let repo = Repo::new("push");
        let mut app = app_on(&repo, "a.txt");
        press(&mut app, "Pp");
        assert_eq!(repo.git(&["rev-parse", "--abbrev-ref", "main@{upstream}"]), "origin/main");
        let shown = text(&mut app);
        assert!(shown.contains("push to origin/main ✓") && shown.contains("origin/main ↑0 ↓0"), "{shown}");
    }

    #[test]
    fn a_fixup_from_the_commit_menu_folds_into_that_commit() {
        let repo = Repo::new("fixup");
        repo.write("b.txt", "b\n");
        repo.git(&["add", "."]);
        repo.git(&["commit", "-q", "-m", "second"]);
        repo.write("c.txt", "c\n");
        repo.git(&["add", "."]);
        repo.git(&["commit", "-q", "-m", "third"]);
        repo.write("b.txt", "b, fixed\n");
        repo.git(&["add", "b.txt"]);
        let mut app = app_on(&repo, "a.txt");
        page_mut(&mut app).folded.clear();
        let second = repo.git(&["rev-parse", "HEAD~1"]);
        goto(&mut app, |r| matches!(r, Row::Commit { hash, section: Section::Recent } if *hash == second));
        press(&mut app, "\nf");
        assert_eq!(repo.git(&["log", "--format=%s"]), "third\nsecond\nfirst");
        assert_eq!(repo.git(&["show", "HEAD~1:b.txt"]), "b, fixed");
    }

    #[test]
    fn switching_to_a_remote_branch_makes_a_local_one() {
        let repo = Repo::new("switch");
        repo.git(&["push", "-q", "origin", "main:review"]);
        repo.git(&["fetch", "-q", "origin"]);
        let mut app = app_on(&repo, "a.txt");
        app.git_switch_to("origin/review");
        assert_eq!(repo.git(&["rev-parse", "--abbrev-ref", "HEAD"]), "review");
        assert_eq!(repo.git(&["rev-parse", "--abbrev-ref", "review@{upstream}"]), "origin/review");
        assert!(text(&mut app).contains(" review "));
    }

    #[test]
    fn a_hard_reset_is_undone_with_u_and_the_undo_is_undone_again() {
        let repo = Repo::new("undo");
        repo.write("b.txt", "b\n");
        repo.git(&["add", "."]);
        repo.git(&["commit", "-q", "-m", "second"]);
        repo.write("a.txt", "one\nedited\nthree\n");
        let second = repo.git(&["rev-parse", "HEAD"]);
        let first = repo.git(&["rev-parse", "HEAD~1"]);
        let mut app = app_on(&repo, "a.txt");
        page_mut(&mut app).folded.clear();
        goto(&mut app, |r| matches!(r, Row::Commit { hash, section: Section::Recent } if *hash == first));
        press(&mut app, "\nrhy");
        assert_eq!(repo.git(&["rev-parse", "HEAD"]), first, "reset --hard ran");
        assert_eq!(std::fs::read_to_string(repo.dir.join("a.txt")).unwrap(), "one\ntwo\nthree\n");

        press(&mut app, "U");
        let shown = text(&mut app);
        assert!(shown.contains("Undo \"reset --hard to") && shown.contains("brings back 1 commit") && shown.contains("uncommitted changes"), "{shown}");
        press(&mut app, "y");
        assert_eq!(repo.git(&["rev-parse", "HEAD"]), second, "the commit is back");
        assert_eq!(std::fs::read_to_string(repo.dir.join("a.txt")).unwrap(), "one\nedited\nthree\n", "and the edit");

        app.open_git_operations();
        let shown = text(&mut app);
        assert!(shown.contains("OPERATIONS") && shown.contains("undo #") && shown.contains("undone"), "{shown}");
    }

    #[test]
    fn undoing_a_commit_leaves_its_changes_staged() {
        let repo = Repo::new("undo_commit");
        repo.write("b.txt", "b\n");
        repo.git(&["add", "b.txt"]);
        let before = repo.git(&["rev-parse", "HEAD"]);
        let mut app = app_on(&repo, "a.txt");
        press(&mut app, "cc");
        let compose = app.compose.as_ref().unwrap().buffer;
        if let Some(ob) = app.buffers.get_mut(compose) {
            let mut c = Cursor::at_start();
            ob.buffer.replace_range(&mut c, 0, 0, "Add b");
        }
        app.compose_submit();
        assert_ne!(repo.git(&["rev-parse", "HEAD"]), before);
        press(&mut app, "Uy");
        assert_eq!(repo.git(&["rev-parse", "HEAD"]), before);
        assert_eq!(repo.git(&["diff", "--cached", "--name-only"]), "b.txt");
    }

    #[test]
    fn a_push_says_why_it_cannot_be_undone() {
        let repo = Repo::new("undo_push");
        let mut app = app_on(&repo, "a.txt");
        press(&mut app, "Pp");
        app.open_git_operations();
        goto(&mut app, |r| matches!(r, Row::Op(_)));
        press(&mut app, "U");
        assert!(page_mut(&mut app).message.as_ref().unwrap().0.contains("can't be taken back"));
    }

    #[test]
    fn w_a_checks_a_branch_out_beside_the_repository_as_its_own_workspace() {
        let repo = Repo::new("worktree");
        let mut app = app_on(&repo, "a.txt");
        let workspaces = app.workspaces.len();
        press(&mut app, "wa");
        page_mut(&mut app).type_text("hotfix");
        press(&mut app, "\n");
        let path = fenix_git::default_worktree_path(&repo.dir, "hotfix");
        assert!(path.join("a.txt").exists(), "checked out beside the repository");
        let canonical = fenix_lsp::normalize(std::fs::canonicalize(&path).unwrap());
        assert!(app.workspaces.workspaces.iter().any(|w| w.project.as_deref() == Some(canonical.as_path())), "opened as a workspace of its own");
        assert!(app.workspaces.len() >= workspaces);
        assert_eq!(fenix_git::list_worktrees(&repo.dir).len(), 2);
        let _ = std::process::Command::new("git").current_dir(&repo.dir).args(["worktree", "remove", "--force", &path.to_string_lossy()]).output();
        let _ = std::fs::remove_dir_all(&path);
    }

    #[test]
    fn layout_panes_keeps_the_old_panel() {
        let repo = Repo::new("panes");
        let mut app = App::with_file(Some(repo.dir.join("a.txt").to_string_lossy().into_owned()));
        app.config.git_layout = Some("panes".into());
        app.open_git();
        assert!(app.git_session.is_some());
        assert!(!app.pages.values().any(|s| matches!(s.model, PageModel::Git(_))));
    }

    #[test]
    fn spc_g_q_closes_the_git_page_in_front() {
        let repo = Repo::new("close-view");
        let mut app = app_on(&repo, "a.txt");
        app.open_git_status();
        let page = app.focused_buffer_id();
        assert!(app.is_page_buffer(page));
        app.close_git_view();
        assert!(!app.pages.contains_key(&page), "closed");
        app.close_git_view();
        assert_eq!(app.status_message.as_ref().map(|m| m.text.as_str()), Some("no Git view in front to close"));
    }

    #[test]
    fn opening_it_again_reuses_the_page() {
        let repo = Repo::new("reuse");
        let mut app = app_on(&repo, "a.txt");
        let first = app.focused_buffer_id();
        app.open_file_from_picker(&repo.dir.join("a.txt"));
        app.open_git_status();
        assert_eq!(app.focused_buffer_id(), first);
        assert_eq!(app.pages.values().filter(|s| matches!(s.model, PageModel::Git(_))).count(), 1);
    }
}
