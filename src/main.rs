use std::io;

fn main() {
    println!("Do you want to convert Celsius to Fahrenheit, or Fahrenheit to Celsius?");
    println!("For celsius to fahrenheit, type: celsius.");
    println!("For fahrenheit to celsius, type: fahrenheit.");

    let mut answer = String::new();

    io::stdin()
        .read_line(&mut answer)
        .expect("You entered an invalid value");

    // Had an issue here where the expression wouldnt evaluate because it includes the trailing newline (\n) in the output, so we have to first trim the \n off

    let answer = answer.trim();

    // took me a while to figure out why the code wasnt working, i had written if == celcius instead of celsius :(
    if answer == "celsius" {
        println!("How many degrees celsius to fahrenheit would you like to convert, please type in a number:");

        let mut number = String::new();
        io::stdin()
            .read_line(&mut number)
            .expect("You did not enter a vild value");

        // Converting the previous string answer to a now a signed 32bit integer
        let number: i32 = number.trim().parse().expect("Please enter a number.");

        // Caclulating the conversion from celsius to fahrenheit. In rust as in c++ integer division truncates towards zero, so 9/5 = 1.8 becomes 1. So we need to make all values floats
        let fahrenheit = 9./5.*(number as f64)+32.;
        println!("{number} degrees celsius is {fahrenheit} degrees fahrenheit.");

    } else if answer == "fahrenheit" {
        println!("How many degrees fahrenheit to celsius would you like to convert, please type in a number:");

        let mut number = String::new();
        io::stdin()
            .read_line(&mut number)
            .expect("You did not enter a vild value");

        // Converting the previous string answer to a now a signed 32bit integer
        let number: i32 = number.trim().parse().expect("Please enter a number.");

        // Caclulating the conversion from celsius to fahrenheit
        let celsius = 5./9.*(number as f64 - 32.0);
        println!("{number} degrees fahrenheit is {celsius} degrees celsius.");

    } else {
        println!("You did not do a valid action, goodbye!");
    };
    
}