mod actions;
mod apply;
mod blame;
mod branch;
mod commit;
mod compare;
mod conflict;
mod diff;
mod disk;
mod files;
mod graph;
mod log;
pub mod oplog;
mod practice;
mod process;
mod rebase;
mod stash;
mod state;
mod status;
mod verbs;
mod worktree;

#[cfg(test)]
mod test_util;

pub use actions::{
    fetch_refspec, remote_url,
    amend_commit, checkout_branch, checkout_side, cherry_pick, commit, create_branch, delete_branch, discard_dir, discard_file,
    fetch, merge, restore_conflict,
    merge_abort, pull, pull_rebase, push, push_force_with_lease, push_set_upstream, rebase, rebase_abort, rebase_continue,
    rebase_skip, reset, revert, seconds_since_fetch, stage_all, stage_file, stash_apply, stash_drop, stash_pop, stash_push,
    unstage_all, unstage_file, ResetMode,
};
pub use apply::{apply_patch, ApplyTarget};
pub use blame::{blame, branch_ages, branches_by_recency, BlameLine};
pub use branch::{list_branches, list_remote_branches, list_tags, Branch};
pub use commit::{commit_meta, commits_between, list_commits, Commit, CommitMeta};
pub use compare::{changed_file_diff, changed_files, fetch_remote, remote_of, show_at, untracked_diff, working_numstat, ChangedFile, Range, Side};
pub use conflict::{find_conflicts, resolve_conflict, Conflict, Resolution};
pub use diff::{commit_diff, diff_refs, file_diff, stash_contents, stash_diff, untracked_in};
pub use files::{list_files, FileEntry};
pub use graph::{assign_lanes, commit_graph, lane_count, GraphCommit, GraphRow};
pub use practice::practice_repository;
pub use log::{checkout_detached, commit_file_diff, commit_files, line_log, log, reachable, LogQuery};
pub use rebase::{rebase_interactive, replayed, todo as rebase_todo, Planned, Replayed, Step};
pub use stash::{list_stashes, Stash};
pub use state::{conflict_sides, in_progress, merge_message, ConflictSides, InProgress};
pub use status::{status, status_and_files, summary, RepoStatus, Summary};
pub use worktree::{add_worktree, checked_out_elsewhere, default_worktree_path, list_worktrees, prune_worktrees, remove_worktree, Worktree};
pub use verbs::{
    ahead_behind, autosquash, autosquash_args, branch_args, commit_args, commit_message, commit_with, contains, create_branch_at,
    default_remote, merge_base, merges_cleanly, pull_merge, push_args, push_tags, push_with, remotes, rename_branch, resolve_base, shortstat, stash_args, stash_with, tag,
    bisect_found, bisect_mark, bisect_reset, bisect_start, delete_remote_tag, delete_tag, ignore, ignore_file, push_tag, spin_off, tag_target, unignore, BisectMark,
    CommitFlags, CommitKind, PushOptions, StashOptions,
};

/// `git <args>` in `repo`, for a read the other functions don't cover
/// (an agent's `git_log` over a range, a diff of one path between
/// refs): its output, or what git said on failure.
pub fn run_args(repo: &std::path::Path, args: &[&str]) -> Result<String, String> {
    process::run_action(repo, &args.iter().map(|a| a.to_string()).collect::<Vec<_>>())
}
