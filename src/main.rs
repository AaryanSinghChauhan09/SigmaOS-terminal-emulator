//! SigmaOS-terminal-emulator — headless VT100/ANSI terminal CLI.
//!
//! Commands:
//!   render <rows>x<cols> [file]     feed bytes (file or stdin), print screen
//!   title <rows>x<cols> [file]      print window title only
//!   probe <rows>x<cols>             built-in demo sequence
//!
//! Examples:
//!   ls --color | sigmaos-terminal-emulator render 24x80
//!   sigmaos-terminal-emulator render 10x40 /tmp/capture.txt

use sigmaos_terminal_emulator::Terminal;
use std::io::Read;
use std::process::ExitCode;

fn parse_size(s: &str) -> Option<(u16, u16)> {
    let (r, c) = s.split_once('x')?;
    Some((r.parse().ok()?, c.parse().ok()?))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 2 {
        eprintln!("usage: terminal-emulator render|title|probe <rows>x<cols> [file]");
        return ExitCode::from(2);
    }
    let (Some((rows, cols)), Some(cmd)) = (parse_size(&args[1]), args.first().map(|s| s.as_str()))
    else {
        return ExitCode::from(2);
    };
    let fail = |e: String| {
        eprintln!("error: {e}");
        ExitCode::FAILURE
    };
    let mut term = match Terminal::new(rows, cols) {
        Ok(t) => t,
        Err(e) => return fail(e.to_string()),
    };
    let data: Vec<u8> = if cmd == "probe" {
        b"\x1b[2J\x1b[H\x1b[1;32mSigmaOS\x1b[0m terminal emulator\r\n\x1b[36mrows=24 cols=80\x1b[0m cursor here -> \x1b[5;10H#".to_vec()
    } else {
        match args.get(2) {
            Some(f) if f != "-" => match std::fs::read(f) {
                Ok(d) => d,
                Err(e) => return fail(format!("{f}: {e}")),
            },
            _ => {
                let mut buf = Vec::new();
                if let Err(e) = std::io::stdin().read_to_end(&mut buf) {
                    return fail(format!("stdin: {e}"));
                }
                buf
            }
        }
    };
    if let Err(e) = term.write(&data) {
        return fail(e.to_string());
    }
    match cmd {
        "title" => {
            println!("{}", term.title);
            ExitCode::SUCCESS
        }
        "render" | "probe" => {
            // trim trailing blank rows for readability
            let mut lines: Vec<String> = Vec::with_capacity(rows as usize);
            for r in 0..rows {
                let mut line = String::new();
                for c in 0..cols {
                    match term.grid.get(r, c) {
                        Ok(cell) => line.push(cell.ch),
                        Err(_) => line.push(' '),
                    }
                }
                lines.push(line.trim_end().to_string());
            }
            while lines.last().is_some_and(|l| l.is_empty()) {
                lines.pop();
            }
            for l in lines {
                println!("{l}");
            }
            eprintln!(
                "[title: {} | cursor ({},{})]",
                term.title, term.cursor.row, term.cursor.col
            );
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("unknown command: {cmd}");
            ExitCode::from(2)
        }
    }
}
