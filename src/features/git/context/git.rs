use std::process::Command;

const MAX_TRACKED_FILES: usize = 20_000;

pub(crate) struct Git<'a> {
    pub cwd: Option<&'a str>,
}

impl Git<'_> {
    pub(crate) fn run(&self, args: &[&str]) -> Result<String, String> {
        self.run_allowing(args, &[])
    }

    /// Run `git` and also accept the given non-zero exit codes as success.
    pub(crate) fn run_allowing(
        &self,
        args: &[&str],
        allowed_exit_codes: &[i32],
    ) -> Result<String, String> {
        let mut command = Command::new("git");
        command.args(args);
        if let Some(cwd) = self.cwd.filter(|value| !value.is_empty()) {
            command.current_dir(cwd);
        }
        let output = command
            .output()
            .map_err(|error| format!("cannot run git: {error}"))?;
        let allowed = output
            .status
            .code()
            .is_some_and(|code| allowed_exit_codes.contains(&code));
        if !output.status.success() && !allowed {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
            let detail = if stderr.is_empty() { stdout } else { stderr };
            return Err(if detail.is_empty() {
                "git command failed".to_string()
            } else {
                detail
            });
        }
        Ok(String::from_utf8_lossy(&output.stdout)
            .trim_end()
            .to_string())
    }

    /// Run a git command and return success as a boolean instead of an error.
    pub(crate) fn ok(&self, args: &[&str]) -> Option<String> {
        self.run(args).ok().filter(|value| !value.is_empty())
    }

    pub(crate) fn tracked_files(&self) -> Result<Vec<String>, String> {
        let output = self.run(&["ls-files", "-z"])?;
        Ok(output
            .split('\0')
            .filter(|entry| !entry.is_empty())
            .take(MAX_TRACKED_FILES)
            .map(str::to_string)
            .collect())
    }

    pub(crate) fn root(&self) -> Result<String, String> {
        self.run(&["rev-parse", "--show-toplevel"])
            .map_err(|error| format!("not a git repository (or any parent): {error}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_repo(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "xfetch-git-runner-{tag}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|time| time.as_nanos())
                .unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        let status = Command::new("git")
            .args(["init", "-q"])
            .current_dir(&dir)
            .status()
            .expect("run git init");
        assert!(status.success(), "git init failed");
        dir
    }

    #[test]
    fn accepts_configured_non_zero_exit_codes() {
        let dir = temp_repo("exit");
        fs::write(dir.join(".gitignore"), "ignored.txt\n").expect("write gitignore");
        let cwd = dir.to_string_lossy().into_owned();
        let git = Git {
            cwd: Some(cwd.as_str()),
        };
        let args = [
            "check-ignore",
            "-v",
            "--non-matching",
            "--",
            "ignored.txt",
            "kept.txt",
        ];
        let output = git.run_allowing(&args, &[1]).expect("configured exit code");
        assert!(output.contains("::\tkept.txt"), "{output}");

        let args = ["check-ignore", "-v", "--non-matching", "--", "kept.txt"];
        assert!(git.run(&args).is_err());
        assert!(git.run_allowing(&args, &[1]).is_ok());
        fs::remove_dir_all(&dir).expect("remove temp dir");
    }
}
