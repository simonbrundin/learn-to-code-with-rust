fn main() {
    apply_to_jobs(5, "Software Engineer");
}

fn apply_to_jobs(number: i32, title: &str) {
    println!("I'm applying to {number} {title} jobs")
}
