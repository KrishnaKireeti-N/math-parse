use std::{
    collections::HashMap,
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
                eprintln!("{}", err.render(inp));
                continue;
            }
        };

        let (expr, vars) = match exb::build(tokens) {
            Ok(expr_and_vars) => expr_and_vars,
            Err(err) => {
                eprintln!("{}", err.render(inp));
                continue;
            }
        };

        let solver = exb::SimpleSolver::new();
        if let Err(err) = expr.validate(&solver) {
            eprintln!("{}", err.render(inp));
            continue;
        }
        println!("Valid Expression: {}", expr);

        if !vars.contains("x") {
            println!("(no x to sample)");
            continue;
        }

        let mut vals = HashMap::with_capacity(vars.len());
        for var in &vars {
            if var != "x" {
                vals.insert(var.clone(), 0.0);
            }
        }

        for i in [-E, 0f64, 1f64, E, PI, 5f64] {
            vals.insert(String::from("x"), i);
            let env = exb::SimpleEnvironment::new(&vals);
            match expr.solve(&solver, &env) {
                Ok(soln) => println!("f({}) = {}", i, soln),
                Err(err) => {
                    eprintln!("{}", err.render(inp));
                    break;
                }
            }
        }
    }
}
