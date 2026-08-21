use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogType {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    pub name: String,
    pub unit: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionLogType {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionLogTypeField {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    pub session_log_type_id: u32,
    pub title: String,
    pub log_type_id: u32,
    pub order: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogSession {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    pub session_log_type_id: u32,
    pub date: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Log {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    pub log_type_id: u32,
    pub value: f64,
    pub timestamp: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub log_session_id: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field_id: Option<u32>,
}

#[derive(Debug, Clone)]
pub struct LogEntryDisplay {
    pub field_title: String,
    pub log_type_name: String,
    pub log_type_unit: String,
    pub value: f64,
    pub timestamp: i64,
}

#[derive(Debug, Clone)]
pub struct SessionWithLogs {
    pub session: LogSession,
    pub template_title: String,
    pub logs: Vec<LogEntryDisplay>,
}

#[derive(Debug, Clone)]
pub struct DayDetail {
    pub sessions: Vec<SessionWithLogs>,
    pub sessionless_logs: Vec<LogEntryDisplay>,
}

fn default_block_color() -> String {
    "#2a6ef5".to_string()
}

fn one() -> u8 { 1 }

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrainingBlock {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    pub title: String,
    pub start_date: i64,
    pub end_date: i64,
    #[serde(default = "default_block_color")]
    pub color: String,
    #[serde(default = "one")]
    pub week_count: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduledSlot {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    pub block_id: u32,
    pub day_of_week: u8,
    pub session_log_type_id: u32,
    pub notes: String,
    #[serde(default)]
    pub week_index: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduledSessionLog {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
    pub slot_id: u32,
    pub date: i64,
    pub log_session_id: u32,
}

#[derive(Debug, Clone)]
pub struct PlannedSession {
    pub slot: ScheduledSlot,
    pub date: i64,
    pub block_title: String,
    pub block_color: String,
    pub template_title: String,
    pub completed: bool,
    pub log_session_id: Option<u32>,
}


