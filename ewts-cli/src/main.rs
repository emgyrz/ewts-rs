use clap::Parser;
use std::fmt::Display;
use std::io::{self, IsTerminal, Read, Write};
use std::process::ExitCode;

#[derive(clap::ValueEnum, Debug, Clone)]
enum SourceType {
    Ewts,
    Unicode,
}

impl Display for SourceType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SourceType::Ewts => f.write_str("ewts"),
            SourceType::Unicode => f.write_str("unicode"),
        }
    }
}

#[derive(Parser, Debug)]
#[command(version, about)]
struct Args {
    /// Type of input symbols
    #[arg(short, long, default_value_t = SourceType::Ewts)]
    source_type: SourceType,

    /// Text to convert; without it, the text is read from stdin
    text: Option<String>,
}

// The result goes to stdout, the warnings to stderr: "warning at byte 1: not EWTS \"q\"".
// Text from stdin is written back as is; text from the argument gets a line break after it.
fn main() -> ExitCode {
    let args = Args::parse();
    let (src, from_stdin) = match args.text {
        Some(input) => (input, false),
        None if io::stdin().is_terminal() => {
            eprintln!(
                "error: no input: pass the text as an argument (`ewts \"bkra shis\"`) or to stdin (`ewts < file.txt`)"
            );
            return ExitCode::from(2);
        }
        None => {
            let mut bytes = Vec::new();
            if let Err(e) = io::stdin().read_to_end(&mut bytes) {
                eprintln!("error: cannot read stdin: {e}");
                return ExitCode::FAILURE;
            }
            // Positions in the warnings count each invalid sequence as U+FFFD (3 bytes).
            (String::from_utf8_lossy(&bytes).into_owned(), true)
        }
    };

    let (result, warnings): (String, Vec<(String, usize, usize)>) = match args.source_type {
        SourceType::Ewts => {
            let r = ewts::ewts_to_unicode(&src);
            let warnings = r.warnings.iter().map(|w| (w.kind.to_string(), w.pos, w.len));
            (r.unicode, warnings.collect())
        }
        SourceType::Unicode => {
            let r = ewts::unicode_to_ewts(&src);
            let warnings = r.warnings.iter().map(|w| (w.kind.to_string(), w.pos, w.ch.len_utf8()));
            (r.ewts, warnings.collect())
        }
    };

    let mut stdout = io::stdout().lock();
    let written = if from_stdin {
        stdout.write_all(result.as_bytes())
    } else {
        writeln!(stdout, "{result}")
    };
    // A closed pipe (`ewts < file | head`) is not an error worth a panic.
    if written.and_then(|()| stdout.flush()).is_err() {
        return ExitCode::FAILURE;
    }
    for (kind, pos, len) in warnings {
        eprintln!("warning at byte {pos}: {kind} {:?}", &src[pos..pos + len]);
    }
    ExitCode::SUCCESS
}
