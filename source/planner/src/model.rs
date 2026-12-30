use chrono::NaiveDate;

#[derive(Clone)]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub done: bool,
    pub goal_id: Option<i64>,
    pub deferred: bool,
}

#[derive(Clone, Default)]
pub struct Goal {
    pub id: i64,
    pub title: String,
    pub category: String,
    pub deadline: String,
}

pub struct Note {
    pub id: i64,
    pub title: String,
    pub body: String,
}

pub fn valid_deadline(value: &str) -> bool {
    value.is_empty() || (value.len() == 10 && NaiveDate::parse_from_str(value, "%Y-%m-%d").is_ok())
}
