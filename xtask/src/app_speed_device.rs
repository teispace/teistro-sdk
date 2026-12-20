//! `cargo xtask app-speed-device ROW`: an adapter's `<package>-app-speed`
//! run where an app runs, its record written beside the desktop ones in
//! `docs/05-testing/app-speed/` and the page regenerated.
//!
//! The binary is cross-built for the row the way its libraries are
//! (`crate::mobile::cross`), with the engine's data built in, as a phone
//! has it. The adapter is the one `check-adapter` names
//! (`crate::adapter`): `TEISTRO_ADAPTER_DIR`, or the one in this tree. It runs on the Android device or emulator `adb` reaches, or on
//! the booted iOS simulator through `simctl spawn`, and what it prints is
//! the record. An iPhone itself needs a signed app to run code, so the
//! `ios-arm64` row is refused here; the simulator runs the Mac's own
//! processor, and its figures are the Mac's, not a phone's, which the
//! record says by naming the simulator.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

use crate::binding::step;
use crate::mobile::{Mobile, Os, cross};

const RECORDED: &str = "docs/05-testing/app-speed";

/// Where the binary is put on an Android device: the one directory a
/// shell user may write to and execute from.
const ANDROID_PATH: &str = "/data/local/tmp/teistro-app-speed";

/// Builds, runs and records the row named.
pub(crate) fn run(root: &Path, name: Option<&str>) -> i32 {
    let Some(row) = name.and_then(Mobile::by_either) else {
        println!(
            "FAIL  name the row to run on: android-arm64, android-arm, android-x64 or \
             ios-sim-arm64, ios-sim-x64"
        );
        return 1;
    };
    // The device's SDK, as Flutter names where the slice goes.
    if row.os == Os::Ios && row.bundle == "iphoneos" {
        println!(
            "FAIL  {} is an iPhone, which runs only a signed app's code; run the simulator's \
             row, or time the app itself",
            row.name
        );
        return 1;
    }
    let adapter = match crate::adapter::Adapter::find(root, None) {
        Ok(Some(adapter)) => adapter,
        Ok(None) => {
            println!(
                "FAIL  no adapter: name one with {}",
                crate::adapter::DIR_VARIABLE
            );
            return 1;
        }
        Err(why) => {
            println!("FAIL  {why}");
            return 1;
        }
    };
    let dir = adapter.part("rust");
    let binary_name = adapter.binary("app-speed");
    let Ok(mut command) = cross(
        root,
        row,
        &dir,
        &["--features", "app-speed", "--bin", &binary_name],
    ) else {
        return 1;
    };
    adapter.embedded(&mut command);
    if step(
        &mut command,
        "",
        &format!("{binary_name} did not build for {}", row.triple),
    )
    .is_err()
    {
        return 1;
    }
    let binary = dir
        .join("target")
        .join(row.triple)
        .join("release")
        .join(&binary_name);
    let commit = crate::app_speed::recorded_commit(root);
    let printed = match row.os {
        Os::Android => android(row, &binary, &commit),
        Os::Ios => simulator(&binary, &commit),
    };
    let Ok(printed) = printed.map_err(|why| println!("FAIL  {why}")) else {
        return 1;
    };
    let mut record: Value = match serde_json::from_str(&printed) {
        Ok(record) => record,
        Err(err) => {
            println!("FAIL  the run printed no record ({err}):\n{printed}");
            return 1;
        }
    };
    // What the record was taken on, so the gate holds a low-end phone to
    // its own budgets and an emulator to none of a phone's.
    let (class, cores) = match row.os {
        Os::Android => android_class(),
        Os::Ios => (String::from("simulator"), Vec::new()),
    };
    if let Some(fields) = record.as_object_mut() {
        fields.insert(String::from("class"), Value::from(class.clone()));
        fields.insert(String::from("cores"), Value::from(cores));
    }
    if class == crate::app_speed::LOW_END {
        println!("ok    every core is a Cortex-A53, A55 or A35: a low-end record");
    }
    let Ok(printed) = serde_json::to_string_pretty(&record) else {
        println!("FAIL  the record did not write back");
        return 1;
    };
    let machine = record["machine"].as_str().unwrap_or("device");
    let file = root
        .join(RECORDED)
        .join(format!("{}-{}.json", row.name, slug(machine)));
    if let Err(err) = fs::write(&file, format!("{}\n", printed.trim_end())) {
        println!("FAIL  {}: {err}", file.display());
        return 1;
    }
    println!("ok    {machine}: recorded into {}", crate::rel(root, &file));
    crate::app_speed::generate(root)
}

/// A machine's name as a file name: letters and digits, the rest one `-`.
fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_owned()
}

fn adb() -> PathBuf {
    let sdk = std::env::var_os("ANDROID_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Android/sdk"))
        });
    sdk.map(|sdk| sdk.join("platform-tools/adb"))
        .filter(|adb| adb.is_file())
        .unwrap_or_else(|| PathBuf::from("adb"))
}

/// What a command printed on success, or why it did not succeed.
fn printed(command: &mut Command) -> Result<String, String> {
    let shown = format!("{command:?}");
    let out = command
        .output()
        .map_err(|err| format!("{shown} did not start: {err}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(format!(
            "{shown} failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

fn android(row: Mobile, binary: &Path, commit: &str) -> Result<String, String> {
    let adb = adb();
    let state = printed(Command::new(&adb).arg("get-state"))
        .map_err(|why| format!("no Android device or emulator is reachable ({why}); start one"))?;
    if state.trim() != "device" {
        return Err(format!(
            "the Android device is `{}`, not ready",
            state.trim()
        ));
    }
    // A device runs each ABI it lists; the binary is one of them.
    let abis = printed(Command::new(&adb).args(["shell", "getprop", "ro.product.cpu.abilist"]))?;
    if !abis.trim().split(',').any(|abi| abi == row.bundle) {
        return Err(format!(
            "the device runs {}, not {}; run the row it does",
            abis.trim(),
            row.bundle
        ));
    }
    printed(Command::new(&adb).arg("push").arg(binary).arg(ANDROID_PATH))?;
    printed(Command::new(&adb).args(["shell", "chmod", "755", ANDROID_PATH]))?;
    printed(Command::new(&adb).args(["shell", &format!("TEISTRO_COMMIT={commit} {ANDROID_PATH}")]))
}

/// The Android device's class and cores: `emulator` where the kernel says
/// it is one, `low-end` where every core is a Cortex-A53, A55 or A35, and
/// `phone` otherwise.
fn android_class() -> (String, Vec<String>) {
    let adb = adb();
    let emulator = printed(Command::new(&adb).args(["shell", "getprop", "ro.kernel.qemu"]))
        .is_ok_and(|value| value.trim() == "1")
        || printed(Command::new(&adb).args(["shell", "getprop", "ro.boot.qemu"]))
            .is_ok_and(|value| value.trim() == "1");
    let cpuinfo =
        printed(Command::new(&adb).args(["shell", "cat", "/proc/cpuinfo"])).unwrap_or_default();
    classify(&cpuinfo, emulator)
}

/// The class and core names a `/proc/cpuinfo` and the emulator flag give.
fn classify(cpuinfo: &str, emulator: bool) -> (String, Vec<String>) {
    let cores: Vec<String> = cpuinfo
        .lines()
        .filter_map(|line| line.split_once(':'))
        .filter(|(key, _)| key.trim() == "CPU part")
        .map(|(_, part)| core_name(part.trim()))
        .collect();
    let low = ["Cortex-A53", "Cortex-A55", "Cortex-A35"];
    let class = if emulator {
        "emulator"
    } else if !cores.is_empty() && cores.iter().all(|core| low.contains(&core.as_str())) {
        crate::app_speed::LOW_END
    } else {
        "phone"
    };
    (class.to_owned(), cores)
}

/// An Arm `CPU part` number as the core it names, or the number itself.
fn core_name(part: &str) -> String {
    let name = match part.to_ascii_lowercase().as_str() {
        "0xd03" => "Cortex-A53",
        "0xd04" => "Cortex-A35",
        "0xd05" => "Cortex-A55",
        "0xd07" => "Cortex-A57",
        "0xd08" => "Cortex-A72",
        "0xd09" => "Cortex-A73",
        "0xd0a" => "Cortex-A75",
        "0xd0b" => "Cortex-A76",
        "0xd0d" => "Cortex-A77",
        "0xd41" => "Cortex-A78",
        "0xd46" => "Cortex-A510",
        "0xd47" => "Cortex-A710",
        "0xd4d" => "Cortex-A715",
        "0xd80" => "Cortex-A520",
        "0xd81" => "Cortex-A720",
        "0xd44" => "Cortex-X1",
        "0xd48" => "Cortex-X2",
        "0xd4e" => "Cortex-X3",
        "0xd82" => "Cortex-X4",
        _ => return part.to_owned(),
    };
    name.to_owned()
}

fn simulator(binary: &Path, commit: &str) -> Result<String, String> {
    let booted = printed(Command::new("xcrun").args(["simctl", "list", "devices", "booted"]))?;
    if !booted.contains("(Booted)") {
        return Err(String::from(
            "no iOS simulator is booted; boot one (`xcrun simctl boot <device>`)",
        ));
    }
    printed(
        Command::new("xcrun")
            .args(["simctl", "spawn", "booted"])
            .arg(binary)
            .env("SIMCTL_CHILD_TEISTRO_COMMIT", commit),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_phone_of_cortex_a53_or_a55_cores_alone_is_low_end() {
        let cpuinfo = |parts: &[&str]| {
            let mut text = String::new();
            for part in parts {
                text.push_str("processor\t: 0\nCPU part\t: ");
                text.push_str(part);
                text.push('\n');
            }
            text
        };
        let (class, cores) = classify(&cpuinfo(&["0xd03", "0xd03", "0xd05"]), false);
        assert_eq!(class, crate::app_speed::LOW_END);
        assert_eq!(cores, ["Cortex-A53", "Cortex-A53", "Cortex-A55"]);
        // A big core among them makes it a phone like any other.
        assert_eq!(classify(&cpuinfo(&["0xd05", "0xd41"]), false).0, "phone");
        // An emulator is never a phone's record, whatever it reports.
        assert_eq!(classify(&cpuinfo(&["0xd03"]), true).0, "emulator");
        // Nothing read is not a low-end phone.
        assert_eq!(classify("", false).0, "phone");
    }

    #[test]
    fn a_machine_becomes_a_file_name() {
        assert_eq!(
            slug("Android emulator, `sdk_gphone64_arm64`"),
            "android-emulator-sdk-gphone64-arm64"
        );
        assert_eq!(
            slug("iOS simulator, iPhone 18 Pro"),
            "ios-simulator-iphone-18-pro"
        );
    }
}
