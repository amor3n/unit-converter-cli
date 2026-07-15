use std::io::{Write, stdin, stdout};

mod helper;

fn main() {
    loop {
        introduction("Unit Conversions");
        let result = conversion_selection();

        match result.as_str() {
            "1" => {
                conversion(Conversion {
                    title: "Celsius↔Fahrenheit",
                    sub1: "Celsius",
                    sub2: "Fahrenheit",
                    options: ConversionOptions::CF,
                });
            }
            "2" => {
                conversion(Conversion {
                    title: "Kilometer↔Miles",
                    sub1: "Kilometer",
                    sub2: "Miles",
                    options: ConversionOptions::KMML,
                });
            }
            "3" => {
                conversion(Conversion {
                    title: "Kg↔Lbs",
                    sub1: "Kg",
                    sub2: "Lbs",
                    options: ConversionOptions::KGLBS,
                });
            }
            _ => {
                println!("option does not exist [ press any key to try again ]");
                stdin()
                    .read_line(&mut String::new())
                    .expect("failed to readline : main");
                helper::clear_terminal();
            }
        }
    }
}

fn introduction(title: &str) {
    helper::clear_terminal();

    if title.len() == 0 {
        panic!("Error fn introduction : Missing Title ");
    }

    // --------------------------

    let mut title_dash_bars: String = Default::default();

    for _ in 0..(title.len() + 1) {
        title_dash_bars.push_str("-");
    }

    let title = format!("{} {} {}", &title_dash_bars, &title, &title_dash_bars);

    // --------------------------

    let mut full_dash_bars: String = Default::default();

    for _ in 0..(title.len()) {
        full_dash_bars.push_str("-");
    }

    // --------------------------

    println!("{}", &full_dash_bars);
    println!("{}", &title);
    println!("{}", &full_dash_bars);
}

fn conversion_selection() -> String {
    println!("[1] : Celsius↔Fahrenheit");
    println!("[2] : km↔miles");
    println!("[3] : kg↔lbs");

    // ------------------------------
    {
        let mut input = String::new();

        stdin()
            .read_line(&mut input)
            .expect("failed to read line : fn unit_options");

        input.trim().to_string()
    }
}

// ----------------------------

struct Conversion {
    title: &'static str,
    sub1: &'static str,
    sub2: &'static str,
    options: ConversionOptions,
}

enum ConversionOptions {
    CF,
    KMML,
    KGLBS,
}

fn conversion(conversion: Conversion) {
    loop {
        introduction(conversion.title);
        print!(
            "enter a number that can either be {} or {} : ",
            conversion.sub1, conversion.sub2
        );
        stdout().flush().unwrap();

        let input = {
            let mut input = String::new();

            stdin()
                .read_line(&mut input)
                .expect("failed to read line : fn unit_options");

            let input = match input.trim().parse::<f64>() {
                Ok(result) => result,
                Err(_) => {
                    println!("please enter a number [ press any key to continue ]");
                    stdin()
                        .read_line(&mut String::new())
                        .expect("failed to readline : main");
                    continue;
                }
            };
            input
        };

        match conversion.options {
            ConversionOptions::CF => c_f(&conversion, input),
            ConversionOptions::KMML => km_ml(&conversion, input),
            ConversionOptions::KGLBS => kg_lbs(&conversion, input),
        }

        println!("[1] : Try Again");
        println!("[2] : return");

        let input = {
            let mut input = String::new();

            stdin()
                .read_line(&mut input)
                .expect("failed to read line : fn unit_options");

            input.trim().to_string()
        };

        match input.as_str() {
            "1" => continue,
            "2" => break,
            _ => {
                println!(
                    "option does not exist returning to unit selection [ press any key to continue ]"
                );
                stdin()
                    .read_line(&mut String::new())
                    .expect("failed to readline : main");
                break;
            }
        };
    }
}

// ----------------------------

const CELSIUS_RATIO: f64 = 5.0 / 9.0;
const FAHRENHEIT_RATIO: f64 = 32.0;

fn c_f(conversion: &Conversion, input: f64) {
    println!(
        "{}↔{} : {}",
        conversion.sub1,
        conversion.sub2,
        (input * CELSIUS_RATIO) + FAHRENHEIT_RATIO
    );

    println!(
        "{}↔{} : {}",
        conversion.sub2,
        conversion.sub1,
        (input - FAHRENHEIT_RATIO) * CELSIUS_RATIO
    );
}

// ----------------------------

const KM_RATIO: f64 = 1.60934;
const ML_RATIO: f64 = 0.621371;

fn km_ml(conversion: &Conversion, input: f64) {
    println!(
        "{}↔{} : {}",
        conversion.sub1,
        conversion.sub2,
        (input * ML_RATIO)
    );

    println!(
        "{}↔{} : {}",
        conversion.sub2,
        conversion.sub1,
        (input * KM_RATIO)
    );
}

// ----------------------------

const KG_RATIO: f64 = 0.45359237;
const LBS_RATIO: f64 = 2.2046226218;

fn kg_lbs(conversion: &Conversion, input: f64) {
    println!(
        "{}↔{} : {}",
        conversion.sub1,
        conversion.sub2,
        (input * LBS_RATIO)
    );

    println!(
        "{}↔{} : {}",
        conversion.sub2,
        conversion.sub1,
        (input * KG_RATIO)
    );
}

// ----------------------------
