use crate::backend::ScreenSize;
use portable_pty::CommandBuilder;

const FISH_CANDIDATES: [&str; 2] = ["/usr/bin/fish", "/bin/fish"];
pub const INPUT_UNDO_SEQUENCE: &[u8] = b"\x1b[57345u";
pub const INPUT_REDO_SEQUENCE: &[u8] = b"\x1b[57346u";
pub const INPUT_CURSOR_TARGET_SEQUENCE: &[u8] = b"\x1b[57347u";
pub const INPUT_REPLACE_RANGE_SEQUENCE: &[u8] = b"\x1b[57348u";
pub const INPUT_CURSOR_BRIDGE_ENV: &str = "CHELOTYPE_INPUT_CURSOR_BRIDGE";
pub const INPUT_CURSOR_BRIDGE_FISH: &str = "fish";
pub const INPUT_CURSOR_TARGET_FILE_ENV: &str = "CHELOTYPE_CURSOR_TARGET_FILE";
pub const INPUT_CURSOR_TARGET_FILE_PLACEHOLDER: &str = "__CHELOTYPE_CURSOR_TARGET_FILE__";

const FISH_CHELOTYPE_INIT: &str = r#"functions -q fish_prompt; and functions -c fish_prompt __chelotype_user_fish_prompt
function fish_prompt
    printf '\e]133;A\e\\'
    __chelotype_user_fish_prompt
    printf '\e]133;B\e\\'
end
function __chelotype_decode_line
    set -l encoded (string sub -s 2 -- $argv[1] | string collect)
    test -n "$encoded"; and printf '%s' "$encoded" | string unescape --style=var
    printf \0
end
function __chelotype_encode_current_line
    set -l line (commandline | string collect --no-trim-newlines)
    set -l encoded (string escape --style=var -- "$line")
    printf 'x%s' (string replace -r '_0A_$' '' -- "$encoded")
end
function __chelotype_slice --argument-names value start length
    test $length -gt 0; or return
    string sub -s $start -l $length -- "$value"
end
function __chelotype_move_cursor_to_target
    set -l operation_files "$CHELOTYPE_CURSOR_TARGET_FILE".cursor-*
    set -l operation_file $operation_files[1]
    test -f "$operation_file"; or return
    set -l target (string trim < "$operation_file")
    command rm "$operation_file"
    string match -qr '^[0-9]+$' -- $target; or return
    set -l line (__chelotype_decode_line (__chelotype_encode_current_line) | string split0)
    set -l line_length (string length -- "$line")
    if test $target -gt $line_length
        commandline -f accept-autosuggestion
        set line (__chelotype_decode_line (__chelotype_encode_current_line) | string split0)
        set line_length (string length -- "$line")
    end
    if test $target -gt $line_length
        set target $line_length
    end
    commandline -C $target
    commandline -f repaint
end
function __chelotype_replace_input_range
    set -l operation_files "$CHELOTYPE_CURSOR_TARGET_FILE".replace-*
    set -l operation_file $operation_files[1]
    test -f "$operation_file"; or return
    set -l payload (command cat "$operation_file" | string collect --allow-empty)
    command rm "$operation_file"
    set -l parts (string split \t -- "$payload")
    test (count $parts) -ge 3; or return
    set -l start $parts[1]
    set -l end $parts[2]
    set -l replacement (__chelotype_decode_line $parts[3] | string split0)
    string match -qr '^[0-9]+$' -- $start; or return
    string match -qr '^[0-9]+$' -- $end; or return
    set -l line (__chelotype_decode_line (__chelotype_encode_current_line) | string split0)
    set -l line_len (string length -- "$line")
    if test $start -gt $line_len
        set start $line_len
    end
    if test $end -gt $line_len
        set end $line_len
    end
    test $start -le $end; or return
    set -l before (__chelotype_slice "$line" 1 $start)
    set -l after (__chelotype_slice "$line" (math $end + 1) (math $line_len - $end))
    set -l new_cursor (math $start + (string length -- "$replacement"))
    commandline --replace "$before$replacement$after"
    commandline -C $new_cursor
    commandline -f repaint
end
bind \e\[57345u undo
bind -M insert \e\[57345u undo
bind \e\[57346u redo
bind -M insert \e\[57346u redo
bind \e\[57347u __chelotype_move_cursor_to_target
bind -M insert \e\[57347u __chelotype_move_cursor_to_target
bind \e\[57348u begin-undo-group __chelotype_replace_input_range end-undo-group
bind -M insert \e\[57348u begin-undo-group __chelotype_replace_input_range end-undo-group
function __chelotype_signal_ready --on-event fish_prompt
    functions -e __chelotype_signal_ready
    test -n "$CHELOTYPE_CURSOR_TARGET_FILE"; and test -f "$CHELOTYPE_CURSOR_TARGET_FILE"; or return
    set -l capabilities ready
    test (string split -f1 . -- $version) -ge 4; and set -a capabilities native-click
    string join ' ' -- $capabilities > "$CHELOTYPE_CURSOR_TARGET_FILE"
end"#;

const ENTER_DIRECTORY: &str = r#"cd -- "$0" 2>/dev/null; exec "$@""#;

pub fn default_shell_command() -> CommandBuilder {
    default_shell_command_in(None, None)
}

pub fn default_shell_command_in(
    directory: Option<&str>,
    size: Option<ScreenSize>,
) -> CommandBuilder {
    shell_command_for_path(&default_shell_path(), directory, size)
}

pub fn default_shell_argv(directory: Option<&str>) -> Vec<String> {
    shell_argv_for_path(&default_shell_path(), directory)
}

pub fn default_shell_command_line(directory: Option<&str>) -> String {
    default_shell_argv(directory)
        .iter()
        .map(|argument| shell_quote(argument))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn default_shell_has_input_edit_bridge() -> bool {
    is_fish_path(&default_shell_path())
}

pub fn default_shell_path() -> String {
    resolve_default_shell(
        std::env::var("CHELOTYPE_SHELL").ok().as_deref(),
        crate::host::environment_value("SHELL").as_deref(),
        crate::host::path_is_file,
    )
}

fn resolve_default_shell(
    configured: Option<&str>,
    environment_shell: Option<&str>,
    exists: impl Fn(&str) -> bool,
) -> String {
    if let Some(shell) = configured.filter(|shell| !shell.trim().is_empty()) {
        return shell.to_string();
    }
    if let Some(shell) = FISH_CANDIDATES.into_iter().find(|path| exists(path)) {
        return shell.to_string();
    }
    environment_shell
        .filter(|shell| !shell.trim().is_empty())
        .unwrap_or("/bin/bash")
        .to_string()
}

fn shell_command_for_path(
    path: &str,
    directory: Option<&str>,
    size: Option<ScreenSize>,
) -> CommandBuilder {
    let argv = shell_argv_for_path(path, directory);
    let mut command = crate::host::command_builder_with_size(&argv[0], size);
    command.args(&argv[1..]);
    if is_fish_path(path) {
        command.env(INPUT_CURSOR_BRIDGE_ENV, INPUT_CURSOR_BRIDGE_FISH);
    }
    command
}

fn shell_argv_for_path(path: &str, directory: Option<&str>) -> Vec<String> {
    let enter_directory = directory
        .map(|directory| ["/bin/sh", "-c", ENTER_DIRECTORY, directory])
        .into_iter()
        .flatten();
    let init = is_fish_path(path)
        .then_some(["--init-command", FISH_CHELOTYPE_INIT])
        .into_iter()
        .flatten();
    enter_directory
        .chain([path])
        .chain(init)
        .map(str::to_string)
        .collect()
}

fn is_fish_path(path: &str) -> bool {
    std::path::Path::new(path)
        .file_name()
        .is_some_and(|name| name == "fish")
}

fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;
    use std::process::Command;

    fn fish_with_noninteractive_commandline() -> Option<&'static str> {
        static FISH: std::sync::OnceLock<Option<&'static str>> = std::sync::OnceLock::new();
        *FISH.get_or_init(|| {
            let fish_path = FISH_CANDIDATES
                .into_iter()
                .find(|path| std::path::Path::new(path).is_file())?;
            let output = Command::new(fish_path)
                .args(["-ic", "commandline --replace probe; commandline"])
                .output()
                .ok()?;
            (output.status.success() && output.stdout == b"probe\n").then_some(fish_path)
        })
    }

    #[test]
    fn configured_shell_overrides_product_default() {
        assert_eq!(
            resolve_default_shell(Some("/usr/bin/zsh"), Some("/bin/bash"), |_| true),
            "/usr/bin/zsh"
        );
    }

    #[test]
    fn fish_is_default_even_when_environment_shell_is_zsh() {
        assert_eq!(
            resolve_default_shell(None, Some("/usr/bin/zsh"), |path| path == "/usr/bin/fish"),
            "/usr/bin/fish"
        );
    }

    #[test]
    fn environment_shell_is_fallback_when_fish_is_unavailable() {
        assert_eq!(
            resolve_default_shell(None, Some("/usr/bin/zsh"), |_| false),
            "/usr/bin/zsh"
        );
    }

    #[test]
    fn shell_starts_in_the_directory_or_stays_when_it_is_gone() {
        let working_directory = |directory: &str| {
            let argv = shell_argv_for_path("/bin/pwd", Some(directory));
            let output = Command::new(&argv[0])
                .args(&argv[1..])
                .current_dir("/usr")
                .env_remove("PWD")
                .output()
                .expect("run in directory");
            String::from_utf8(output.stdout).expect("directory")
        };
        assert_eq!(working_directory("/dev"), "/dev\n");
        assert_eq!(working_directory("/no such directory"), "/usr\n");
    }

    #[test]
    fn bash_is_last_resort() {
        assert_eq!(resolve_default_shell(None, None, |_| false), "/bin/bash");
    }

    #[test]
    fn fish_command_installs_chelotype_undo_redo_bindings() {
        let command = shell_command_for_path("/usr/bin/fish", None, None);
        let argv = command
            .get_argv()
            .iter()
            .map(|arg| arg.as_os_str())
            .collect::<Vec<_>>();

        assert_eq!(
            argv,
            vec![
                OsStr::new("/usr/bin/fish"),
                OsStr::new("--init-command"),
                OsStr::new(FISH_CHELOTYPE_INIT),
            ]
        );
        assert_eq!(
            command.get_env(INPUT_CURSOR_BRIDGE_ENV),
            Some(OsStr::new("fish"))
        );
    }

    #[test]
    fn non_fish_command_is_not_modified() {
        let command = shell_command_for_path("/bin/bash", None, None);
        let argv = command
            .get_argv()
            .iter()
            .map(|arg| arg.as_os_str())
            .collect::<Vec<_>>();

        assert_eq!(argv, vec![OsStr::new("/bin/bash")]);
        assert_eq!(command.get_env(INPUT_CURSOR_BRIDGE_ENV), None);
    }

    #[test]
    fn shell_command_line_quotes_fish_init_for_container_exec() {
        let line = shell_argv_for_path("/usr/bin/fish", None)
            .iter()
            .map(|argument| shell_quote(argument))
            .collect::<Vec<_>>()
            .join(" ");

        assert!(line.starts_with("'/usr/bin/fish' '--init-command' 'functions -q fish_prompt"));
        assert!(line.contains("__chelotype_user_fish_prompt"));
        assert!(line.contains("57346u redo"));
        assert!(line.contains("__chelotype_move_cursor_to_target"));
        assert!(line.contains("__chelotype_replace_input_range"));
        assert!(line.contains("accept-autosuggestion"));
    }

    #[test]
    fn fish_input_bridge_is_not_ready_before_the_first_prompt() {
        let Some(fish_path) = FISH_CANDIDATES
            .into_iter()
            .find(|path| std::path::Path::new(path).is_file())
        else {
            eprintln!("skipping fish bridge readiness test because fish is not installed");
            return;
        };
        let ready_path =
            std::env::temp_dir().join(format!("chelotype-bridge-ready-{}", std::process::id()));
        std::fs::write(&ready_path, "").expect("bridge ready file");
        let output = Command::new(fish_path)
            .env(INPUT_CURSOR_TARGET_FILE_ENV, &ready_path)
            .args([
                "--init-command",
                FISH_CHELOTYPE_INIT,
                "-c",
                r#"command cat "$CHELOTYPE_CURSOR_TARGET_FILE""#,
            ])
            .output()
            .expect("run fish bridge readiness check");
        let _ = std::fs::remove_file(&ready_path);

        assert!(output.status.success());
        assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    }

    #[test]
    fn fish_input_bridge_advertises_native_clicks_from_fish_4() {
        let Some(fish_path) = FISH_CANDIDATES
            .into_iter()
            .find(|path| std::path::Path::new(path).is_file())
        else {
            eprintln!("skipping fish bridge capability test because fish is not installed");
            return;
        };
        let version = Command::new(fish_path)
            .arg("--version")
            .output()
            .expect("run fish --version");
        let major_version = String::from_utf8_lossy(&version.stdout)
            .trim()
            .rsplit(' ')
            .next()
            .and_then(|version| version.split('.').next())
            .and_then(|major| major.parse::<u32>().ok())
            .expect("fish major version");
        let ready_path = std::env::temp_dir().join(format!(
            "chelotype-bridge-capabilities-{}",
            std::process::id()
        ));
        std::fs::write(&ready_path, "").expect("bridge ready file");
        let status = Command::new(fish_path)
            .env(INPUT_CURSOR_TARGET_FILE_ENV, &ready_path)
            .args([
                "--init-command",
                FISH_CHELOTYPE_INIT,
                "-c",
                "emit fish_prompt",
            ])
            .status()
            .expect("run fish bridge capability check");
        let capabilities = std::fs::read_to_string(&ready_path).expect("bridge ready file");
        let _ = std::fs::remove_file(&ready_path);

        assert!(status.success());
        assert_eq!(
            capabilities,
            if major_version >= 4 {
                "ready native-click\n"
            } else {
                "ready\n"
            }
        );
    }

    #[test]
    fn fish_replace_input_range_edits_the_exact_characters() {
        let Some(fish_path) = fish_with_noninteractive_commandline() else {
            eprintln!("skipping fish replace range test because commandline needs a PTY");
            return;
        };
        let operation_path =
            std::env::temp_dir().join(format!("chelotype-replace-range-{}", std::process::id()));
        let output = Command::new(fish_path)
            .env(INPUT_CURSOR_TARGET_FILE_ENV, &operation_path)
            .args([
                "--init-command",
                FISH_CHELOTYPE_INIT,
                "-ic",
                r#"
commandline --replace abcdefghij
commandline -C 8
printf '3\t8\txXYZ_0A_next' > "$CHELOTYPE_CURSOR_TARGET_FILE.replace-00000000000000000000"
__chelotype_replace_input_range
set -l current (commandline)
printf '%s\n%s\n' (string escape --style=var -- "$current") (commandline -C)
commandline --replace abcdefghij
printf '3\t8\tx' > "$CHELOTYPE_CURSOR_TARGET_FILE.replace-00000000000000000001"
__chelotype_replace_input_range
set current (commandline)
printf '%s\n%s\n' (string escape --style=var -- "$current") (commandline -C)
commandline --replace abcdefghij
printf '3\t8\txXYZ_0A_0A_' > "$CHELOTYPE_CURSOR_TARGET_FILE.replace-00000000000000000002"
__chelotype_replace_input_range
set current (commandline)
printf '%s\n%s\n' (string escape --style=var -- "$current") (commandline -C)
"#,
            ])
            .output()
            .expect("run fish replace range check");
        let _ = std::fs::remove_file(&operation_path);

        assert!(
            output.status.success(),
            "fish replace range check failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "abcXYZ_20_nextij\n11\nabcij\n3\nabcXYZ_20_20_ij\n8\n"
        );
    }

    #[test]
    #[serial_test::serial]
    fn flatpak_shell_command_runs_host_shell_through_flatpak_spawn() {
        crate::host::set_flatpak_test_override(Some(true));
        unsafe {
            std::env::set_var("CHELOTYPE_SHELL", "/bin/sh");
        }

        let command = default_shell_command();
        let argv = command
            .get_argv()
            .iter()
            .map(|arg| arg.as_os_str())
            .collect::<Vec<_>>();

        assert_eq!(
            argv,
            vec![
                OsStr::new("flatpak-spawn"),
                OsStr::new("--host"),
                OsStr::new("/bin/sh"),
            ]
        );

        unsafe {
            std::env::remove_var("CHELOTYPE_SHELL");
        }
        crate::host::set_flatpak_test_override(None);
    }
}
