//! cpucheck: which CPU features does a program need, and does this CPU have them?

mod cpu;
mod output;
mod report;
mod result;
mod scan;

use std::io::{IsTerminal, Write};
use std::path::Path;
use std::process::ExitCode;

use result::CheckResult;

const USAGE: &str = "Usage: cpucheck FILE [--json] [--cpu-flags FILE] [--report out.html]

  --json             print JSON instead of a table
  --cpu-flags FILE   compare with saved /proc/cpuinfo or lscpu text
  --report FILE      also write an HTML report
  -h, --help         show this help

Exit code: 0 all features present, 1 something is missing, 2 error.";

#[derive(Debug, Default)]
struct Options {
    file: String,
    json: bool,
    cpu_flags: Option<String>,
    report: Option<String>,
}

fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut options = Options::default();
    let mut args = args.iter();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--json" => options.json = true,
            "--cpu-flags" => options.cpu_flags = Some(value_of(arg, args.next())?),
            "--report" => options.report = Some(value_of(arg, args.next())?),
            _ if arg.starts_with('-') => return Err(format!("unknown option {arg}")),
            _ if options.file.is_empty() => options.file = arg.clone(),
            _ => return Err("only one FILE is allowed".to_string()),
        }
    }

    if options.file.is_empty() {
        return Err("no FILE given (try --help)".to_string());
    }
    Ok(options)
}

fn value_of(option: &str, value: Option<&String>) -> Result<String, String> {
    match value {
        Some(value) if !value.starts_with('-') => Ok(value.clone()),
        _ => Err(format!("{option} needs a file name")),
    }
}

fn check(options: &Options) -> Result<CheckResult, String> {
    let data =
        std::fs::read(&options.file).map_err(|e| format!("cannot open {}: {e}", options.file))?;
    let features = cpu::known_features();
    let usage = scan::scan_file(&data, &features)?;

    let (cpu_name, saved_flags) = match &options.cpu_flags {
        Some(path) => (format!("flags from {path}"), Some(read_flags(path)?)),
        None => ("this machine".to_string(), None),
    };

    Ok(CheckResult {
        file: options.file.clone(),
        cpu: cpu_name,
        rows: result::make_rows(&features, &usage, saved_flags.as_deref()),
    })
}

fn read_flags(path: &str) -> Result<Vec<String>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("cannot open {path}: {e}"))?;
    cpu::parse_flags(&text).ok_or_else(|| format!("no \"flags\" line in {path}"))
}

fn write_report(path: &str, input: &str, result: &CheckResult) -> Result<(), String> {
    // Never overwrite the program we have just checked.
    let same_file = Path::new(path).canonicalize().ok() == Path::new(input).canonicalize().ok();
    if same_file {
        return Err("the report would overwrite the input file".to_string());
    }
    std::fs::write(path, report::html_page(result)).map_err(|e| format!("cannot write {path}: {e}"))
}

/// Returns true when the CPU has every needed feature.
fn run(args: &[String]) -> Result<bool, String> {
    let options = parse_args(args)?;
    let result = check(&options)?;

    if let Some(path) = &options.report {
        write_report(path, &options.file, &result)?;
    }

    let text = if options.json {
        output::json_text(&result)
    } else {
        let no_color = std::env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty());
        let colour = std::io::stdout().is_terminal() && !no_color;
        output::table(&result, colour)
    };
    print_text(&text);

    Ok(result.missing().is_empty())
}

/// println! would panic when the output is cut, for example by `| head`.
fn print_text(text: &str) {
    let _ = std::io::stdout().write_all(text.as_bytes());
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|a| a == "-h" || a == "--help") {
        print_text(&format!("{USAGE}\n"));
        return ExitCode::SUCCESS;
    }

    match run(&args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(message) => {
            eprintln!("cpucheck: {message}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|a| a.to_string()).collect()
    }

    #[test]
    fn reads_the_options() {
        let options = parse_args(&args(&["a.out", "--json", "--cpu-flags", "cpu.txt"])).unwrap();
        assert_eq!(options.file, "a.out");
        assert!(options.json);
        assert_eq!(options.cpu_flags.as_deref(), Some("cpu.txt"));
    }

    #[test]
    fn rejects_wrong_options() {
        assert!(parse_args(&args(&[])).is_err());
        assert!(parse_args(&args(&["a", "b"])).is_err());
        assert!(parse_args(&args(&["a", "--nope"])).is_err());
        assert!(parse_args(&args(&["a", "--report"])).is_err());
    }

    #[test]
    fn missing_input_file_is_an_error() {
        assert!(run(&args(&["this-file-does-not-exist"])).is_err());
    }
}
