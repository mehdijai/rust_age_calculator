use std::io;
mod age_calculator;
#[macro_use]
mod app;

use crate::app::{AppMode, select_mode};

use self::age_calculator::BirthDate;

fn main() {
    header!();
    let selected_mode = select_mode();

    match selected_mode {
        Err(e) => println!("Error: {}", e),
        Ok(mode) => match mode {
            AppMode::Combined => match read_birthday_combined() {
                Err(e) => println!("Error: {}", e),
                _ => (),
            },
            AppMode::Separated => match read_birthday_separated() {
                Err(e) => println!("Error: {}", e),
                _ => (),
            },
        },
    }
}

fn read_birthday_combined() -> Result<(), String> {
    let mut birthday_dmy = String::new();

    println!("Enter your birthday in Day/Month/Year format:");
    io::stdin()
        .read_line(&mut birthday_dmy)
        .expect("Invalid value");

    let birthday_parts: Vec<&str> = birthday_dmy.trim().split("/").collect();

    if birthday_parts.len() != 3 {
        return Err("Birthday must be like 6/8/2000.".to_string());
    }

    let birth_day = *birthday_parts
        .get(0)
        .expect(&format!("Day value doesn't exist in {birthday_dmy}"));

    let birth_day: u8 = birth_day.trim().parse().expect("Invalid number.");

    let birth_month = *birthday_parts
        .get(1)
        .expect(&format!("Month value doesn't exist in {birthday_dmy}"));

    let birth_month: u8 = birth_month.trim().parse().expect("Invalid number.");

    let birth_year = *birthday_parts
        .get(2)
        .expect(&format!("Year value doesn't exist in {birthday_dmy}"));

    let birth_year: u16 = birth_year.trim().parse().expect("Invalid number.");

    BirthDate::new(birth_year, birth_month, birth_day).age();

    Ok(())
}

fn read_birthday_separated() -> Result<(), String> {
    let mut birth_year = String::new();
    let mut birth_month = String::new();
    let mut birth_day = String::new();

    println!("Enter your birth year:");
    io::stdin()
        .read_line(&mut birth_year)
        .expect("Invalid value");

    let birth_year: u16 = birth_year.trim().parse().expect("Invalid number");

    println!("Enter your birth month:");
    io::stdin()
        .read_line(&mut birth_month)
        .expect("Invalid value");

    let birth_month: u8 = birth_month.trim().parse().expect("Invalid number");

    println!("Enter your birth day:");
    io::stdin()
        .read_line(&mut birth_day)
        .expect("Invalid value");

    let birth_day: u8 = birth_day.trim().parse().expect("Invalid number");

    BirthDate::new(birth_year, birth_month, birth_day).age();

    Ok(())
}
