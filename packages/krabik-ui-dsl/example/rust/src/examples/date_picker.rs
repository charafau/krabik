//! Date picker: compact fields open the platform picker; inline calendars
//! stay visible. Also times, date and time together, and a bounded range.

use krabik_ui_dsl::command::Command;
use krabik_ui_dsl::ui::{
    DatePicker, DatePickerMode, DatePickerValue, DateValue, Text, TimeValue, Widget,
};

use crate::common::{COLOR_TEXT, body, caption, page};

// State

/// One value per picker on the page.
#[derive(Debug)]
pub struct DatePickerState {
    date: DateValue,
    inline_date: DateValue,
    time: TimeValue,
    date_time_date: DateValue,
    date_time: TimeValue,
    range_date: DateValue,
}

impl Default for DatePickerState {
    fn default() -> Self {
        Self {
            date: DateValue::new(2026, 11, 12),
            inline_date: DateValue::new(2026, 11, 12),
            time: TimeValue::new(10, 30),
            date_time_date: DateValue::new(2026, 11, 12),
            date_time: TimeValue::new(10, 30),
            range_date: DateValue::new(2026, 6, 15),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum DatePickerMsg {
    Date(DatePickerValue),
    InlineDate(DatePickerValue),
    RangeDate(DatePickerValue),
    Time(DatePickerValue),
    DateTime(DatePickerValue),
}

impl DatePickerState {
    pub fn update(&mut self, msg: DatePickerMsg) -> Command<DatePickerMsg> {
        match msg {
            DatePickerMsg::Date(value) => self.date = value.date().unwrap_or(self.date),
            DatePickerMsg::InlineDate(value) => {
                self.inline_date = value.date().unwrap_or(self.inline_date);
            }
            DatePickerMsg::RangeDate(value) => {
                self.range_date = value.date().unwrap_or(self.range_date);
            }
            DatePickerMsg::Time(value) => self.time = value.time().unwrap_or(self.time),
            DatePickerMsg::DateTime(value) => {
                self.date_time_date = value.date().unwrap_or(self.date_time_date);
                self.date_time = value.time().unwrap_or(self.date_time);
            }
        }
        Command::none()
    }
}

// View

pub fn view(state: &DatePickerState) -> Widget<DatePickerMsg> {
    page(
        "Date picker",
        "Compact fields open the platform picker; inline calendars stay visible.",
        body![
            Text::new(format!("Compact: {}", state.date))
                .size(18)
                .color(COLOR_TEXT),
            DatePicker::new(state.date)
                .on_change(DatePickerMsg::Date)
                .accessibility_label("Compact date"),
            caption("Tap the field to open the native date picker."),
            Text::new(format!("Inline: {}", state.inline_date))
                .size(18)
                .color(COLOR_TEXT),
            DatePicker::new(state.inline_date)
                .mode(DatePickerMode::Inline)
                .on_change(DatePickerMsg::InlineDate)
                .accessibility_label("Inline date"),
            caption("The inline calendar reports every selected day."),
            Text::new(format!("Time: {}", state.time))
                .size(18)
                .color(COLOR_TEXT),
            DatePicker::time(state.time)
                .time_range(TimeValue::new(8, 0), TimeValue::new(18, 0))
                .on_change(DatePickerMsg::Time)
                .accessibility_label("Time"),
            caption("Time pickers use the same widget; values are bounded to 08:00-18:00."),
            Text::new(format!(
                "Date and time: {} {}",
                state.date_time_date, state.date_time
            ))
            .size(18)
            .color(COLOR_TEXT),
            DatePicker::date_time(state.date_time_date, state.date_time)
                .on_change(DatePickerMsg::DateTime)
                .accessibility_label("Date and time"),
            caption("Date-and-time pickers report both components together."),
            Text::new(format!("Bounded: {}", state.range_date))
                .size(18)
                .color(COLOR_TEXT),
            DatePicker::new(state.range_date)
                .range(DateValue::new(2026, 1, 1), DateValue::new(2026, 12, 31))
                .on_change(DatePickerMsg::RangeDate)
                .accessibility_label("Bounded date"),
            caption("Dates outside 2026 are clamped to the nearest bound."),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_pickers_update_their_dates() {
        let mut state = DatePickerState::default();
        let _ = state.update(DatePickerMsg::Date(DatePickerValue::Date(DateValue::new(
            2027, 1, 2,
        ))));
        assert_eq!(state.date, DateValue::new(2027, 1, 2));
        let _ = state.update(DatePickerMsg::InlineDate(DatePickerValue::Date(
            DateValue::new(2027, 3, 4),
        )));
        assert_eq!(state.inline_date, DateValue::new(2027, 3, 4));
    }

    #[test]
    fn time_and_range_pickers_update_their_values() {
        let mut state = DatePickerState::default();
        let _ = state.update(DatePickerMsg::Time(DatePickerValue::Time(TimeValue::new(
            9, 45,
        ))));
        assert_eq!(state.time, TimeValue::new(9, 45));
        let _ = state.update(DatePickerMsg::DateTime(DatePickerValue::DateTime {
            date: DateValue::new(2027, 2, 3),
            time: TimeValue::new(18, 15),
        }));
        assert_eq!(state.date_time_date, DateValue::new(2027, 2, 3));
        assert_eq!(state.date_time, TimeValue::new(18, 15));
        let _ = state.update(DatePickerMsg::RangeDate(DatePickerValue::Date(
            DateValue::new(2026, 8, 1),
        )));
        assert_eq!(state.range_date, DateValue::new(2026, 8, 1));
    }
}
