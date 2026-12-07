//! Owner unit: md-consent
//! Under-18 refusal (PRV-025).

/// A calendar date (no time zone), validated at construction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    year: u16,
    month: u8,
    day: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DriverAgeError {
    #[error("not a calendar date")]
    BadDate,
    #[error("date of birth is in the future")]
    BornInFuture,
    #[error("driver is under 18")]
    Under18,
}

impl Date {
    pub fn new(year: u16, month: u8, day: u8) -> Result<Date, DriverAgeError> {
        let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
        let max = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => return Err(DriverAgeError::BadDate),
        };
        if day == 0 || day > max {
            return Err(DriverAgeError::BadDate);
        }
        Ok(Date { year, month, day })
    }
}

/// Admit a driver only if 18 or older on `today`; under 18 is refused.
pub fn admit_driver(date_of_birth: Date, today: Date) -> Result<(), DriverAgeError> {
    if date_of_birth > today {
        return Err(DriverAgeError::BornInFuture);
    }
    // Eighteenth birthday; 29 Feb falls on 1 Mar in a non-leap year.
    let eighteenth = Date::new(date_of_birth.year + 18, date_of_birth.month, date_of_birth.day)
        .or_else(|_| Date::new(date_of_birth.year + 18, 3, 1))?;
    if today >= eighteenth {
        Ok(())
    } else {
        Err(DriverAgeError::Under18)
    }
}
