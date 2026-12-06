use nepteer_system_snapshot_diagnostic::{
    parse_args, write_report, Command, MonotonicClock, Outcome,
};
use std::io::Write;
fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let result = match parse_args(&args) {
        Ok(Command::Help) => {
            return text_exit("nepteer-system-snapshot-diagnostic --help | --version | --snapshot\nWindows x64 only. --snapshot performs one read-only acquisition. W3 authorization required for physical testing. No arguments never acquires. JSON stdout; no automatic file/network output.\n");
        }
        Ok(Command::Version) => {
            return text_exit(&format!(
                "nepteer-system-snapshot-diagnostic {} {}\n",
                env!("CARGO_PKG_VERSION"),
                option_env!("NEPTEER_DIAGNOSTIC_REVISION").unwrap_or("unverified-local-build")
            ));
        }
        Err(outcome) => Err((outcome, None)),
        Ok(Command::Snapshot) => run(),
    };
    let outcome = match result {
        Ok(report) => {
            if write_report(&report, &mut std::io::stdout().lock()).is_err() {
                eprintln!("OutputFailure: diagnostic output incomplete; exit 74");
                Outcome::OutputFailure
            } else {
                report.outcome
            }
        }
        Err((outcome, error)) => {
            let value = serde_json::json!({"schema":"nepteer.system-snapshot-diagnostic.v1", "outcome":outcome, "exit_code":outcome.exit_code(), "error":error, "measurements":null, "revision":option_env!("NEPTEER_DIAGNOSTIC_REVISION").unwrap_or("unverified-local-build"), "platform":std::env::consts::OS, "architecture":std::env::consts::ARCH});
            let output = format!("{value}\n");
            if write_stdout(output.as_bytes()).is_err() {
                eprintln!("OutputFailure: exit 74");
                Outcome::OutputFailure
            } else {
                eprintln!("{outcome:?}; use --help for invocation. No security or privilege changes are supported.");
                outcome
            }
        }
    };
    outcome.exit_code().into()
}
fn run() -> Result<
    nepteer_system_snapshot_diagnostic::Report,
    (
        Outcome,
        Option<nepteer_system_snapshot_diagnostic::DiagnosticError>,
    ),
> {
    #[cfg(all(windows, target_arch = "x86_64", target_env = "msvc"))]
    {
        nepteer_system_snapshot_diagnostic::snapshot(
            &mut nepteer_system_snapshot_diagnostic::windows::Native,
            &mut MonotonicClock::default(),
        )
        .map_err(|error| (Outcome::InternalFailure, Some(error)))
    }
    #[cfg(not(all(windows, target_arch = "x86_64", target_env = "msvc")))]
    {
        let _ = MonotonicClock::default();
        Err((Outcome::Unsupported, None))
    }
}

fn write_stdout(bytes: &[u8]) -> std::io::Result<()> {
    let mut writer = std::io::stdout().lock();
    writer.write_all(bytes).and_then(|_| writer.flush())
}
fn text_exit(text: &str) -> std::process::ExitCode {
    if write_stdout(text.as_bytes()).is_ok() {
        0.into()
    } else {
        eprintln!("OutputFailure: exit 74");
        74.into()
    }
}
