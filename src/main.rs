use std::io::{self, Write};

mod exb;

//#[global_allocator]
//static ALLOC: dhat::Alloc = dhat::Alloc;

fn main() {
    //let _profiler = dhat::Profiler::new_heap();

    loop {
        println!();
        print!(">>> ");
        io::stdout().flush().expect("Failed to flush to stdout");
        let mut rdline = String::new();
        if io::stdin().read_line(&mut rdline).is_err() {
            // IO error
            eprintln!("BAD INPUT");
            break;
        }
        let inp = rdline.trim();

        if inp.is_empty() || inp == "q" || inp == "exit" {
            // Ctrl+D / quit
            break;
        }

        let tokens = match exb::tokenize(inp) {
            Ok(tokens) => tokens,
            Err(err) => {
                eprintln!("{}", err.string(inp));
                continue;
            }
        };

        let expr = match exb::build(tokens.into_iter().peekable()) {
            Ok(expr) => expr,
            Err(err) => {
                eprintln!("{}", err.string(inp));
                continue;
            }
        };
        println!("{}", expr);

        let soln = match expr.solve(&exb::SimpleSolver::default()) {
            Ok(val) => val,
            Err(err) => {
                eprintln!("{}", err.string(inp));
                continue;
            }
        };

        println!("{soln}");
    }
}
