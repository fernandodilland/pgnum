//! The same numbers with several templates.

use pgnum::{Error, Template};

fn main() -> Result<(), Error> {
    let numbers = ["1234.5", "-0.456", "98765.4321"];
    println!(
        "{:<14}{:>16}{:>16}{:>16}",
        "", numbers[0], numbers[1], numbers[2]
    );
    for text in [
        "9,999.99",
        "FM9,999.00",
        "0000.0",
        "S9999.9",
        "9999.99PR",
        "9999th",
        "FMRN",
        "9.99EEEE",
    ] {
        let template = Template::new(text)?;
        print!("{text:<14}");
        for number in numbers {
            print!("{:>16}", format!("[{}]", template.decimal(number)?));
        }
        println!();
    }

    let template = Template::new("FM9,999.00")?;
    println!(
        "\n1,234.56 with FM9,999.00: {}, and like to_number, {}",
        template.read("1,234.56")?,
        template.read_like_postgres("1,234.56")?
    );
    Ok(())
}
