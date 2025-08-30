use chrono::{Datelike, Local, NaiveDate};

pub struct BirthDate {
    year: u16,
    month: u8,
    day: u8,
}

impl BirthDate {
    pub fn new(year: u16, month: u8, day: u8) -> BirthDate {
        if month < 1 || month > 12 {
            panic!("Month must be between 1 and 12, given {}", month);
        }
        if day < 1 || day > 31 {
            panic!("Day must be between 1 and 21, given {}", day);
        }

        let current_year: u16 = Local::now().year() as u16;

        if year > current_year {
            panic!("You are not born yet?");
        }

        BirthDate { year, month, day }
    }

    pub fn age(&self) {
        let current_date = Local::now();
        let mut year_diff = (current_date.year() as u16) - self.year;
        let mut month_diff: i8 = (current_date.month() as i8) - (self.month as i8);

        if month_diff < 0 {
            year_diff -= 1;
            month_diff += 12;
        }

        let mut days_diff: i8 = (current_date.day() as i8) - (self.day as i8);

        if days_diff < 0 {
            month_diff -= 1;
            let days_in_prev_month = if current_date.month() == 1 {
                31
            } else {
                NaiveDate::from_ymd_opt(current_date.year(), current_date.month(), 1)
                    .unwrap()
                    .pred_opt()
                    .unwrap()
                    .day() as i8
            };
            days_diff += days_in_prev_month;
        }

        println!(
            "You are {} years old, {} months and {} days",
            year_diff, month_diff, days_diff
        );
    }
}
