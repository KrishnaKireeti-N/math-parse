use std::io;

mod exb;

fn main() {
    let res: Result<(), exb::Error> = loop {
        let mut inp = String::new();

        if let Err(_) = io::stdin().read_line(&mut inp) {
            // IO error
            break Err(exb::Error::BadInput);
        } else if inp.len() == 0 {
            // Ctrl+D
            break Ok(());
        }

        let expr = match exb::build(inp) {
            Ok(expr) => expr,
            Err(err) => {
                break Err(err);
            }
        };

        let soln = match expr.solve() {
            Ok(val) => val,
            Err(err) => {
                break Err(err);
            }
        };

        println!("{soln}");
    };

    if let Err(err) = res {
        eprintln!("--{:?}", err);
    }
}
