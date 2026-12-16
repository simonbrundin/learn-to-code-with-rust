fn color_to_number(color: &str) -> i32 {
    match color {
        "red" => 1,
        "green" => 2,
        "blue" => 3,
        _ => 0,
    }
    // if color == "red" {
    //     return 1;
    // } else if color == "green" {
    //     return 2;
    // } else if color == "blue" {
    //     return 3;
    // } else {
    //     return 0;
    // }
}

fn factorial(number: i32) -> i32 {
    let mut result = 1;
    for n in 1..=number {
        result = result * n;
    }
    println!("The factorial of {number} is {result}");

    return result;
}

fn main() {
    println!("Hello, world!");
    color_to_number("red");
    factorial(5);
}

/*

Define a `factorial` function that calculates the
factorial of a number. The factorial is the product
of multiplying a number by every incremental
number leading up to it, starting from 1.

Examples:
The factorial of 5 is 5 * 4 * 3 * 2 * 1 = 120
factorial(5) should return 120.

The factorial of 4 is 4 * 3 * 2 * 1 = 24
factorial(4) should return 24.

Implement two solutions/functions for the problem.
The first solution should not use recursion.
The second solution should use recursion.
*/
