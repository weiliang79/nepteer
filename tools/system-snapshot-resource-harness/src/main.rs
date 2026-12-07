use nepteer_system_snapshot_resource_harness::contract::{parse, Command};
use std::{io::Write, path::Path};
fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let code=match parse(&args) {
        Ok(Command::Help)=>text("nepteer-system-snapshot-resource-harness --help | --version | measure <absolute-W2-path> --evidence-dir <new-directory>\nOne immutable W2 child, fixed --snapshot. Physical execution requires separate W3.1B authorization. No arguments never launches. Evidence: resource.json, w2-stdout.bin, w2-stderr.bin. Exit 0 means complete evidence, NOT policy acceptance or P08 closure.\n"),
        Ok(Command::Version)=>text(&format!("nepteer-system-snapshot-resource-harness {} {}\n",env!("CARGO_PKG_VERSION"),option_env!("NEPTEER_HARNESS_REVISION").unwrap_or("unverified-local-build"))),
        Err(e)=>{eprintln!("Invalid invocation: {e}");64},
        Ok(Command::Measure{target,evidence_dir})=>run(Path::new(&target),Path::new(&evidence_dir)),
    };
    code.into()
}
fn text(s: &str) -> u8 {
    if std::io::stdout().lock().write_all(s.as_bytes()).is_ok() {
        0
    } else {
        74
    }
}
fn run(target: &Path, dir: &Path) -> u8 {
    #[cfg(all(windows, target_arch = "x86_64", target_env = "msvc"))]
    {
        if let Err(e) = std::fs::create_dir(dir) {
            eprintln!("New evidence directory required before launch: {e}");
            return 74;
        }
        nepteer_system_snapshot_resource_harness::windows::measure(target, dir)
    }
    #[cfg(not(all(windows, target_arch = "x86_64", target_env = "msvc")))]
    {
        let _ = (target, dir);
        eprintln!("Unsupported: Windows x64 MSVC required; no child launched");
        65
    }
}
