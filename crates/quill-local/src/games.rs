use rustix::process::getuid;
use std::fs::{self, File};
use std::io::Read;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

const LARGEST: u64 = 1024 * 1024;
const STEAM: &str = "steamapps/common/";
const STEAM_TOOLS: [&str; 4] = [
    "Proton",
    "SteamLinuxRuntime",
    "Steamworks",
    "Steam Controller",
];
const MARKS: [&str; 4] = [
    "SteamAppId",
    "SteamGameId",
    "LUTRIS_GAME_UUID",
    "HEROIC_APP_NAME",
];
const SYSTEM: [&str; 6] = ["/usr/", "/bin/", "/opt/", "/lib", "/nix/", "/app/"];
const RUNNERS: [&str; 7] = [
    "/pressure-vessel/",
    "/ubuntu12_",
    "/umu/",
    "/SteamLinuxRuntime",
    "/runners/",
    "/tools/",
    "/compatibilitytools.d/",
];
const HELPERS: [&str; 60] = [
    "agent",
    "battle.net",
    "blizzardbrowser",
    "blizzarderror",
    "bottles",
    "cmd",
    "conhost",
    "control",
    "crashpad_handler",
    "discord",
    "dllhost",
    "eabackgroundservice",
    "eadesktop",
    "epicwebhelper",
    "explorer",
    "galaxyclient",
    "galaxyclient helper",
    "heroic",
    "iexplore",
    "itch",
    "lsass",
    "lutris",
    "msiexec",
    "notepad",
    "origin",
    "playnite.desktopapp",
    "playnite.fullscreenapp",
    "plugplay",
    "regedit",
    "rpcss",
    "rundll32",
    "services",
    "setup",
    "socialclubhelper",
    "start",
    "steam",
    "steamwebhelper",
    "svchost",
    "system update",
    "tabtip",
    "taskmgr",
    "ubisoftconnect",
    "umu",
    "uninstaller",
    "upc",
    "uplaywebcore",
    "wineboot",
    "winecfg",
    "wineconsole",
    "winedbg",
    "winedevice",
    "winefile",
    "winemenubuilder",
    "wineserver",
    "wordpad",
    "wowvoiceproxy",
    "xalia",
    "yt-dlp",
    "deno",
    "node",
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Process {
    program: String,
    command: String,
    is_marked: bool,
}

fn bytes(file: &Path) -> Vec<u8> {
    let mut bytes = Vec::new();
    if let Ok(file) = File::open(file) {
        let _ = file.take(LARGEST).read_to_end(&mut bytes);
    }
    bytes
}

fn last(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or_default().trim()
}

fn is_marked(variables: &[u8]) -> bool {
    variables.split(|byte| *byte == 0).any(|line| {
        let line = String::from_utf8_lossy(line);
        let known = line.split_once('=');
        known
            .is_some_and(|(name, value)| MARKS.contains(&name) && !matches!(value.trim(), "" | "0"))
    })
}

fn is_of_steam(path: &str) -> bool {
    let path = path.replace('\\', "/");
    let Some((_, own)) = path.split_once(STEAM) else {
        return false;
    };
    let is_tool = STEAM_TOOLS.iter().any(|tool| own.starts_with(tool));
    own.contains('/') && !is_tool
}

fn windows_name(path: &str) -> Option<&str> {
    let name = last(path);
    let (stem, ending) = name.rsplit_once('.')?;
    ending.eq_ignore_ascii_case("exe").then_some(stem)
}

fn is_helper(stem: &str) -> bool {
    let stem = stem.to_lowercase();
    let is_named = |word| stem.ends_with(word);
    HELPERS.contains(&stem.as_str())
        || ["launcher", "updater", "installer"]
            .into_iter()
            .any(is_named)
}

impl Process {
    fn read(folder: &Path) -> Self {
        let program = fs::read_link(folder.join("exe")).unwrap_or_default();
        let command = bytes(&folder.join("cmdline"));
        let command = command.split(|byte| *byte == 0).next();
        Self {
            program: program.to_string_lossy().into_owned(),
            command: String::from_utf8_lossy(command.unwrap_or_default()).into_owned(),
            is_marked: is_marked(&bytes(&folder.join("environ"))),
        }
    }

    fn is_installed_game(&self) -> bool {
        let is_runner = RUNNERS.iter().any(|part| self.program.contains(part));
        let is_system = SYSTEM.iter().any(|folder| self.program.starts_with(folder));
        self.is_marked
            && self.program.starts_with('/')
            && !is_system
            && !is_runner
            && !is_helper(last(&self.program))
    }

    fn game(&self) -> Option<String> {
        if let Some(stem) = windows_name(&self.command) {
            return (!is_helper(stem)).then(|| stem.to_owned());
        }
        let known = [&self.program, &self.command];
        let own = known.into_iter().find(|path| is_of_steam(path));
        let own = own.or(self.is_installed_game().then_some(&self.program));
        own.map(|path| last(path).to_owned())
    }
}

fn games_in(processes: &Path, user: u32) -> impl Iterator<Item = String> {
    let folders = fs::read_dir(processes).into_iter().flatten().flatten();
    let is_own = move |folder: &fs::DirEntry| {
        let name = folder.file_name();
        let is_process = name
            .to_string_lossy()
            .bytes()
            .all(|byte| byte.is_ascii_digit());
        is_process && folder.metadata().is_ok_and(|known| known.uid() == user)
    };
    let own = folders.filter(is_own);
    own.filter_map(|folder| Process::read(&folder.path()).game())
}

pub fn playing() -> Option<String> {
    games_in(Path::new("/proc"), getuid().as_raw()).next()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    fn game(program: &str, command: &str, is_marked: bool) -> Option<String> {
        let process = Process {
            program: program.into(),
            command: command.into(),
            is_marked,
        };
        process.game()
    }

    #[test]
    fn a_game_is_known_by_its_place_its_name_or_its_marks() {
        let proton = "/games/steamapps/common/Proton 11/files/bin/wine-preloader";
        for (program, command, is_marked, name) in [
            (
                proton,
                r"Z:\games\steamapps\common\Portal\hl2.exe",
                true,
                "hl2",
            ),
            (proton, r"S:\common\Portal\hl2.EXE", true, "hl2"),
            (
                "/usr/bin/wine-preloader",
                r"C:\Games\WoW\Wow.exe",
                false,
                "Wow",
            ),
            (
                "/data/steamapps/common/Hades/hades",
                "./hades",
                true,
                "hades",
            ),
            (
                "/usr/bin/java",
                "/x/steamapps/common/Spire/jre",
                false,
                "jre",
            ),
            ("/home/a/Games/tux/tux", "tux", true, "tux"),
        ] {
            assert_eq!(game(program, command, is_marked).as_deref(), Some(name));
        }
    }

    #[test]
    fn launchers_tools_and_other_programs_are_no_games() {
        let steam = "/home/a/.local/share/Steam/ubuntu12_32/steam";
        let runtime = "/x/steamapps/common/SteamLinuxRuntime_4/pressure-vessel/bin/pv";
        for (program, command, is_marked) in [
            (
                "/usr/bin/wine-preloader",
                r"C:\B\Battle.net\Battle.net.exe",
                true,
            ),
            (
                "/usr/bin/wine-preloader",
                r"C:\windows\system32\services.exe",
                true,
            ),
            (
                "/usr/bin/wine-preloader",
                r"C:\B\Battle.net Launcher.exe",
                true,
            ),
            (
                "/x/steamapps/common/Proton 11/files/bin/wineserver",
                "wineserver",
                true,
            ),
            (runtime, "pv", true),
            (
                "/home/a/.local/share/umu/steamrt4/pressure-vessel/srt-bwrap",
                "bwrap",
                true,
            ),
            (steam, steam, true),
            ("/usr/bin/python3.14", "lutris-wrapper: WoW", true),
            ("/usr/bin/nvim", "nvim", false),
            ("/home/a/Games/tux/tux", "tux", false),
            ("", "", true),
        ] {
            assert_eq!(game(program, command, is_marked), None, "{command}");
        }
    }

    #[test]
    fn only_marks_with_a_value_count() {
        assert!(is_marked(b"HOME=/home/a\0SteamAppId=620\0"));
        assert!(is_marked(b"HEROIC_APP_NAME=Quail\0"));
        assert!(!is_marked(
            b"SteamAppId=0\0OTHER=SteamAppId=5\0LUTRIS_GAME_UUID="
        ));
        assert!(!is_marked(b""));
    }

    #[test]
    fn the_processes_of_the_user_are_looked_through() {
        let folder = tempfile::tempdir().unwrap();
        let user = getuid().as_raw();
        let first = |folder: &Path, user| games_in(folder, user).next();
        let add = |name: &str, program: &str, command: &str| {
            let own = folder.path().join(name);
            fs::create_dir(&own).unwrap();
            symlink(program, own.join("exe")).unwrap();
            fs::write(own.join("cmdline"), command).unwrap();
        };
        add(
            "12",
            "/usr/bin/sleep",
            "sleep\x0020\0/x/steamapps/common/Hades/a\0",
        );
        add("self", "/usr/bin/wine", "C:\\a\\Wow.exe");
        assert_eq!(first(folder.path(), user), None);
        add("40", "/usr/bin/wine", "C:\\a\\Wow.exe\0-uid\0wow");
        assert_eq!(first(folder.path(), user).as_deref(), Some("Wow"));
        assert_eq!(first(folder.path(), user + 1), None);
        assert_eq!(first(&folder.path().join("none"), user), None);
    }

    #[test]
    #[ignore = "looks at the programs that run now"]
    fn what_runs_now_is_told() {
        let start = std::time::Instant::now();
        let all: Vec<_> = games_in(Path::new("/proc"), getuid().as_raw()).collect();
        println!("{all:?} after {:?}", start.elapsed());
    }
}
