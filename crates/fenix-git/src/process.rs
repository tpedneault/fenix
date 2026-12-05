use std::path::Path;
use std::process::Command;

/// `git` on Windows, run with this flag, doesn't flash a console window
/// per spawn -- `fenix-gui` has no console of its own to inherit.
/// Purely cosmetic (no bearing on why a run fails), but real spam
/// reduction given how often this crate's callers shell out.
pub(crate) fn git_command(repo: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new("git");
    cmd.current_dir(repo).args(args);
    // Fenix has no terminal for git to hand an interactive prompt to, so
    // anything that would open one has to be defused up front or the
    // command hangs forever with no way to answer it and no sign of why:
    //
    // - `GIT_EDITOR`/`GIT_SEQUENCE_EDITOR`: `rebase --continue`, `merge`,
    //   `revert` and `cherry-pick` all launch an editor for a commit or
    //   todo message. `true` exits 0 immediately, which git reads as
    //   "accept the prepared message unchanged" -- exactly what an
    //   editor-less client wants.
    // - `GIT_TERMINAL_PROMPT=0`: makes `fetch`/`push` against a repo
    //   needing credentials fail with a real error instead of blocking
    //   on a username prompt nobody can see.
    cmd.env("GIT_EDITOR", "true").env("GIT_SEQUENCE_EDITOR", "true").env("GIT_TERMINAL_PROMPT", "0");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// The variables `git_command` sets, for a `git` run on a remote
/// project's machine.
const GIT_ENV: [(&str, &str); 3] = [("GIT_EDITOR", "true"), ("GIT_SEQUENCE_EDITOR", "true"), ("GIT_TERMINAL_PROMPT", "0")];

/// How a `git` run to its end went.
pub(crate) struct Ran {
    pub(crate) code: Option<i32>,
    pub(crate) stdout: Vec<u8>,
    pub(crate) stderr: Vec<u8>,
}

impl Ran {
    fn success(&self) -> bool {
        self.code == Some(0)
    }
}

/// `git args...` in a repository on a remote project's machine, run
/// there over its connection: `None` for a repository on this one.
/// `env` is set over `git_command`'s own.
fn run_there(repo: &Path, args: &[&str], env: &[(&str, &str)], stdin: Option<&[u8]>) -> Option<std::io::Result<Ran>> {
    let mut all: Vec<(&str, &str)> = GIT_ENV.iter().filter(|(key, _)| !env.iter().any(|(set, _)| set == key)).copied().collect();
    all.extend_from_slice(env);
    let ran = fenix_vfs::run_there(repo, fenix_vfs::Run { program: "git", args, env: &all, stdin })?;
    Some(ran.map(|ran| Ran { code: ran.code, stdout: ran.stdout, stderr: ran.stderr }))
}

/// `git args...` in `repo`, wherever it is, to its end.
pub(crate) fn run(repo: &Path, args: &[&str]) -> std::io::Result<Ran> {
    if let Some(ran) = run_there(repo, args, &[], None) {
        return ran;
    }
    let out = git_command(repo, args).output()?;
    Ok(Ran { code: out.status.code(), stdout: out.stdout, stderr: out.stderr })
}

/// Shells `git args...` with its working directory set to `repo` (every
/// operation here targets a *specific* repository, unlike `fenix-docker`,
/// which talks to one daemon regardless of cwd -- mirrors `fenix-project`'s
/// own `root: &Path`-scoped convention instead), returning stdout split
/// into lines on success, or empty on any failure (missing binary,
/// non-zero exit, not a repo) -- never a hard error.
pub(crate) fn run_lines(repo: &Path, args: &[&str]) -> Vec<String> {
    let Ok(output) = run(repo, args) else { return Vec::new() };
    if !output.success() {
        return Vec::new();
    }
    String::from_utf8_lossy(&output.stdout).lines().map(str::to_string).collect()
}

/// Runs `git args...` in `repo`, returning stdout on success or stderr
/// (or a synthetic message if the binary itself couldn't be launched) on
/// failure -- the caller decides what to do with either (render into a
/// buffer, show as an error, etc.). Same shape as `fenix-docker::process::
/// run_action`.
pub(crate) fn run_action(repo: &Path, args: &[String]) -> Result<String, String> {
    run_action_env(repo, args, &[])
}

/// `run_action` with some environment variables set over the defaults --
/// an interactive rebase's own `GIT_SEQUENCE_EDITOR`, say.
pub(crate) fn run_action_env(repo: &Path, args: &[String], env: &[(&str, &str)]) -> Result<String, String> {
    while_index_locked(|| run_action_env_once(repo, args, env))
}

/// Whether git refused because another `git` held the index's lock --
/// which it checks before changing anything.
fn index_locked(err: &str) -> bool {
    err.contains("index.lock") && err.contains("File exists")
}

/// Runs `action`, again a few times while the index is locked: a read of
/// the repository (a `git status` refreshing the index) can hold the lock
/// for a moment just as an operation starts -- staging files in quick
/// succession, with the page reading between them.
fn while_index_locked(mut action: impl FnMut() -> Result<String, String>) -> Result<String, String> {
    let mut result = action();
    for _ in 0..5 {
        match &result {
            Err(err) if index_locked(err) => {
                std::thread::sleep(std::time::Duration::from_millis(40));
                result = action();
            }
            _ => break,
        }
    }
    result
}

fn run_action_env_once(repo: &Path, args: &[String], env: &[(&str, &str)]) -> Result<String, String> {
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let ran = match run_there(repo, &args, env, None) {
        Some(ran) => ran,
        None => {
            let mut command = git_command(repo, &args);
            for (key, value) in env {
                command.env(key, value);
            }
            command.output().map(|out| Ran { code: out.status.code(), stdout: out.stdout, stderr: out.stderr })
        }
    };
    match ran {
        Ok(out) if out.success() => Ok(String::from_utf8_lossy(&out.stdout).into_owned()),
        Ok(out) => Err(String::from_utf8_lossy(&out.stderr).into_owned()),
        Err(err) => Err(format!("couldn't run git: {err}")),
    }
}

/// `git args...`'s stdout as raw bytes -- a blob's exact content.
pub(crate) fn run_bytes(repo: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    match run(repo, args) {
        Ok(out) if out.success() => Ok(out.stdout),
        Ok(out) => Err(String::from_utf8_lossy(&out.stderr).into_owned()),
        Err(err) => Err(format!("couldn't run git: {err}")),
    }
}

/// Whether `git args...` exits 0 -- for the commands whose answer *is*
/// the exit status (`merge-base --is-ancestor`).
pub(crate) fn run_status(repo: &Path, args: &[&str]) -> bool {
    run(repo, args).is_ok_and(|out| out.success())
}

/// `run_action`, but with `stdin` piped into the child -- what `git
/// apply` needs, since a patch arrives as text this process built in
/// memory (see `apply::apply_patch`) rather than as a file on disk.
/// Same never-panics, `Ok(stdout)`/`Err(stderr)` contract as
/// `run_action`; a write failure on the pipe is reported the same way a
/// non-zero exit is, since from the caller's point of view both mean
/// "the patch didn't apply."
pub(crate) fn run_action_stdin(repo: &Path, args: &[String], stdin: &str) -> Result<String, String> {
    while_index_locked(|| run_action_stdin_once(repo, args, stdin))
}

fn run_action_stdin_once(repo: &Path, args: &[String], stdin: &str) -> Result<String, String> {
    use std::io::Write;
    use std::process::Stdio;

    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    if let Some(ran) = run_there(repo, &args, &[], Some(stdin.as_bytes())) {
        return match ran {
            Ok(out) if out.success() => Ok(String::from_utf8_lossy(&out.stdout).into_owned()),
            Ok(out) => Err(String::from_utf8_lossy(&out.stderr).into_owned()),
            Err(err) => Err(format!("couldn't run git: {err}")),
        };
    }
    let mut cmd = git_command(repo, &args);
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = match cmd.spawn() {
        Ok(child) => child,
        Err(err) => return Err(format!("couldn't run git: {err}")),
    };
    // Dropped (closing the pipe) before `wait_with_output`, or git would
    // block forever waiting for an EOF that never comes.
    if let Some(mut pipe) = child.stdin.take() {
        if let Err(err) = pipe.write_all(stdin.as_bytes()) {
            return Err(format!("couldn't send the patch to git: {err}"));
        }
    }
    match child.wait_with_output() {
        Ok(out) if out.status.success() => Ok(String::from_utf8_lossy(&out.stdout).into_owned()),
        Ok(out) => Err(String::from_utf8_lossy(&out.stderr).into_owned()),
        Err(err) => Err(format!("couldn't run git: {err}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_action_stdin_reports_an_error_for_an_unrecognized_subcommand() {
        let result = run_action_stdin(&std::env::temp_dir(), &["not-a-real-subcommand".to_string()], "payload\n");
        assert!(result.is_err());
    }

    #[test]
    fn an_action_refused_for_a_held_index_lock_runs_again() {
        let mut tries = 0;
        let result = while_index_locked(|| {
            tries += 1;
            if tries < 3 {
                Err("fatal: Unable to create '/r/.git/index.lock': File exists.".to_string())
            } else {
                Ok("done".to_string())
            }
        });
        assert_eq!((result, tries), (Ok("done".to_string()), 3));
        // Any other failure is final at once.
        let mut tries = 0;
        let _ = while_index_locked(|| {
            tries += 1;
            Err("fatal: pathspec 'x' did not match any files".to_string())
        });
        assert_eq!(tries, 1);
    }

    #[test]
    fn run_lines_returns_empty_outside_a_git_repo() {
        // The OS temp dir itself is never a git repo.
        assert!(run_lines(&std::env::temp_dir(), &["status"]).is_empty());
    }

    #[test]
    fn run_action_reports_an_error_for_an_unrecognized_subcommand() {
        let result = run_action(&std::env::temp_dir(), &["not-a-real-subcommand".to_string()]);
        assert!(result.is_err());
    }
}
