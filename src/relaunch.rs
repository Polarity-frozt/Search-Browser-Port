//! Port of `Relaunch.swift`: how the app comes back after Restart - a shell
//! that waits for this process to be gone, then opens the bundle again.
//!
//! The pure parts (the script and the argument builders) are ported as they
//! are. `open` is macOS; on Windows the equivalent is `start` on the exe.

/// The shell's script. $1 is the pid to outlive, $2 the bundle identifier
/// to see come back (empty: not checked); the rest is the `open` command.
pub const SCRIPT: &str = r#"pid=$1; id=$2; shift 2
while kill -0 "$pid" 2>/dev/null; do sleep 0.1; done
n=0
while [ $n -lt 50 ] && [ -n "$(/usr/bin/lsappinfo find pid="$pid" 2>/dev/null)" ]; do sleep 0.1; n=$((n+1)); done
n=0
while :; do
  if "$@"; then
    [ -z "$id" ] && exit 0
    m=0
    while [ $m -lt 30 ]; do
      [ -n "$(/usr/bin/lsappinfo find bundleid="$id" 2>/dev/null)" ] && exit 0
      sleep 0.1; m=$((m+1))
    done
  fi
  n=$((n+1)); [ $n -ge 5 ] && exit 1
  sleep 0.5
done"#;

/// `/bin/sh` and what to give it.
pub fn arguments(pid: i32, bundle_identifier: Option<&str>, command: &[String]) -> Vec<String> {
    let mut out = vec![
        "-c".to_string(),
        SCRIPT.to_string(),
        "sh".to_string(),
        pid.to_string(),
        bundle_identifier.unwrap_or("").to_string(),
    ];
    out.extend(command.iter().cloned());
    out
}

/// `open` and what to give it: the bundle, and the variables that made this
/// a test run, since `open` starts from a fresh environment.
pub fn open(bundle: &str, environment: &[(&str, String)]) -> Vec<String> {
    let mut arguments = vec!["/usr/bin/open".to_string()];
    for key in ["SEARCH_PROBE", "SEARCH_FEED"] {
        if let Some((_, value)) = environment.iter().find(|(k, _)| *k == key) {
            arguments.push("--env".into());
            arguments.push(format!("{}={}", key, value));
        }
    }
    arguments.push(bundle.to_string());
    arguments
}

/// The Windows equivalent: a detached shell that waits for `pid` to exit,
/// then starts `exe` again. `tasklist` is the wait, `start` the relaunch.
pub fn windows_command(pid: u32, exe: &str) -> String {
    format!(
        "cmd /c \"for /l %i in (1,1,600) do (tasklist /fi \\\"PID eq {pid}\\\" | find \\\"{pid}\\\" >nul || goto run & timeout /t 1 /nobreak >nul) :run start \\\"\\\" \\\"{exe}\\\"\""
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_start_with_the_script_and_the_pid() {
        let command = vec!["/usr/bin/open".to_string(), "/Applications/Search.app".into()];
        let args = arguments(42, Some("app.search"), &command);
        assert_eq!(args[0], "-c");
        assert_eq!(args[1], SCRIPT);
        assert_eq!(args[2], "sh");
        assert_eq!(args[3], "42");
        assert_eq!(args[4], "app.search");
        assert_eq!(&args[5..], &command[..]);
    }

    #[test]
    fn empty_bundle_is_empty_string() {
        let args = arguments(7, None, &[]);
        assert_eq!(args[4], "");
    }

    #[test]
    fn open_carries_test_environment_only() {
        let env = vec![("SEARCH_PROBE", "1".to_string()), ("OTHER", "2".to_string())];
        assert_eq!(
            open("/Applications/Search.app", &env),
            vec!["/usr/bin/open", "--env", "SEARCH_PROBE=1", "/Applications/Search.app"]
        );
    }
}
