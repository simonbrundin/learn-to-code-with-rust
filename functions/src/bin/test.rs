fn main() {
    apply_to_jobs(5, "Software Engineer");
    is_even(13);
    alphabets("hebro");
}

fn apply_to_jobs(number: i32, title: &str) {
    println!("I'm applying to {number} {title} jobs")
}

fn is_even(number: i32) -> bool {
    if number % 2 == 0 {
        return true;
    } else {
        return false;
    }
}

fn alphabets(text: &str) -> (bool, bool) {
    let mut answer = (false, false);
    if text.contains('a') {
        answer.0 = true;
    }
    if text.contains('z') {
        answer.1 = true;
    }
    println!("{:?}", answer);
    return answer;
}
