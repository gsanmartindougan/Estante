use super::*;

pub(super) fn update_system_clock(window: &ListWindow) {
    let now = chrono::Local::now();
    let format = match window.get_date_format().as_str() {
        "mdy" => "%m/%d/%Y",
        "ymd" => "%Y-%m-%d",
        _ => "%d/%m/%Y",
    };
    window.set_status_time(now.format("%H:%M").to_string().into());
    window.set_status_date(now.format(format).to_string().into());
}

pub(super) fn update_battery_status(window: &ListWindow) {
    if let Some(status) = crate::power::read_battery_status() {
        window.set_battery_percentage(i32::from(status.percentage));
        window.set_battery_charging(status.charging);
        window.set_battery_full(status.full);
        window.set_battery_present(true);
    } else {
        window.set_battery_present(false);
    }
}

pub(super) fn chrono_utc_now() -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    let days = seconds.div_euclid(86_400);
    let day_seconds = seconds.rem_euclid(86_400);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let mut year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = month_prime + if month_prime < 10 { 3 } else { -9 };
    year += i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        day_seconds / 3600,
        (day_seconds % 3600) / 60,
        day_seconds % 60
    )
}
