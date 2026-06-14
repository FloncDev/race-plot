use std::env;

fn main() {
    tracing_subscriber::fmt::init();

    let args: Vec<String> = env::args().collect();

    // Get the file path from the first arg
    let file_path = args
        .get(1)
        .expect("Please provide a file path as the first argument");

    // Parse the file
    //
}
