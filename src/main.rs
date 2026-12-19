use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let cmd = match args.get(1) {
        Some(c) => c.to_lowercase(),
        None => {
            print_usage();
            return;
        }
    };

    let rest = &args[2..];

    match cmd.as_str() {
        "hi" | "hello" => println!("hello back"),
        "print" => {
            // skip an optional "--" if passed directly after "print"
            let to_print = match rest.first().map(|s| s.as_str()) {
                Some("--") => &rest[1..],
                _ => rest,
            };
            println!("{}", to_print.join(" "));
        }
        "sum" => run_math(rest, '+', |a, b| Ok(a + b)),
        "sub" => run_math(rest, '-', |a, b| Ok(a - b)),
        "mul" => run_math(rest, '*', |a, b| Ok(a * b)),
        "dev" | "div" => run_math(rest, '/', |a, b| {
            if b == 0.0 {
                Err("Cannot divide by zero".to_string())
            } else {
                Ok(a / b)
            }
        }),
        "flor" | "floor" => run_math(rest, '/', |a, b| {
            if b == 0.0 {
                Err("Cannot divide by zero".to_string())
            } else {
                Ok((a / b).floor())
            }
        }),
        "-v" | "-V" | "--version" => {
            println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        }
        "help" | _ => print_usage(),
    }
}

fn run_math<F>(args: &[String], sep: char, operation: F)
where
    F: Fn(f64, f64) -> Result<f64, String>,
{
    match parse_numbers(args, sep).and_then(|(a, b)| operation(a, b)) {
        Ok(result) => println!("{}", result),
        Err(e) => eprintln!("Error: {}", e),
    }
}

fn parse_numbers(args: &[String], sep: char) -> Result<(f64, f64), String> {
    if args.len() == 1 {
        let parts: Vec<&str> = args[0].split(sep).collect();
        if parts.len() == 2 {
            let a = parts[0]
                .trim()
                .parse::<f64>()
                .map_err(|_| "Invalid first number")?;
            let b = parts[1]
                .trim()
                .parse::<f64>()
                .map_err(|_| "Invalid second number")?;
            return Ok((a, b));
        }
    } else if args.len() == 2 {
        let a = args[0].parse::<f64>().map_err(|_| "Invalid first number")?;
        let b = args[1]
            .parse::<f64>()
            .map_err(|_| "Invalid second number")?;
        return Ok((a, b));
    }

    Err(format!("Provide two numbers (e.g., `5{}1` or `5 1`)", sep))
}

fn print_usage() {
    println!("Usage:");
    println!("  greeter <hi|hello>");
    println!("  greeter print [--] <text...>");
    println!("  greeter <sum|sub|mul|dev|flor> <a+b | a b>");
    println!("  {} --version", env!("CARGO_PKG_NAME"));
}
