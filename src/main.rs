use std::{
    f64::consts::{E, PI},
    io::{self, Write},
};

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

        let (expr, mut vars) = match exb::build(tokens.into_iter().peekable()) {
            Ok(expr_and_vars) => expr_and_vars,
            Err(err) => {
                eprintln!("{}", err.string(inp));
                continue;
            }
        };
        println!("{}", expr);

        for i in [-E, 0f64, 1f64, E, PI, 5f64] {
            vars.insert(String::from("x"), i);
            let solver = exb::SimpleSolver::new(&vars);
            let soln = match expr.solve(&solver) {
                Ok(soln) => soln,
                Err(err) => {
                    eprintln!("{}", err.string(inp));
                    break;
                }
            };
            println!("f(x) = {}", soln);
        }
    }
}
