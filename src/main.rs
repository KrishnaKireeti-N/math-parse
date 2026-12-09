use std::io::{self, Write};

mod exb;

fn main() {
    loop {
        print!("\n");
        print!(">>> ");
        io::stdout().flush().expect("Failed to flush to stdout");
        let mut inp = String::new();
        if let Err(_) = io::stdin().read_line(&mut inp) {
            // IO error
            eprintln!("BAD INPUT");
            break ();
        }
        let inp = inp.trim();

        if inp.len() == 0 || inp == "q" || inp == "exit" {
            // Ctrl+D / quit
            break ();
        }

        let tokens = match exb::tokenize(&inp) {
            Ok(tokens) => tokens,
            Err(err) => {
                eprintln!("{}", err.string(&inp));
                continue;
            }
        };

        let expr = match exb::build(tokens.into_iter().peekable()) {
            Ok(expr) => expr,
            Err(err) => {
                eprintln!("{}", err.string(&inp));
                continue;
            }
        };

        let soln = match expr.solve(&exb::Solver {
            ops: &exb::Operators::default(),
        }) {
            Ok(val) => val,
            Err(err) => {
                eprintln!("{}", err.string(&inp));
                continue;
            }
        };

        println!("{soln}");
    }
}
