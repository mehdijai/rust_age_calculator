use std::io;

macro_rules! header {
    () => {
        println!("========================================");
        println!("=========== Age Calculator =============");
        println!("========================================");
        println!("");
    };
}

pub enum AppMode {
    Separated,
    Combined,
}

pub fn select_mode() -> Result<AppMode, String> {
    println!("Select mode:");
    println!("- (1) Separated mode (Ask for year, month and day separately)");
    println!("- (2) Combined  mode (Enter the D/M/Y format. e.g. 6/8/1982)");

    let mut input = String::new();

    io::stdin()
        .read_line(&mut input)
        .map_err(|_| "Failed to read input".to_string())?;

    let choice_int: i32 = input
        .trim()
        .parse()
        .map_err(|_| "Failed to parse the number.".to_string())?;

    let choice = match choice_int {
        1 => AppMode::Separated,
        2 => AppMode::Combined,
        _ => return Err("Must be 1 or 2".to_string()),
    };

    Ok(choice)
}
