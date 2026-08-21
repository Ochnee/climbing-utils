use idb::*;
use serde::de::DeserializeOwned;
use serde_wasm_bindgen;
use wasm_bindgen::JsValue;

use super::models::*;

const DAY_SECS: i64 = 86400;

// --- Helpers ---

async fn get_all_from_store<T: DeserializeOwned>(db: &Database, store_name: &str) -> Result<Vec<T>, Error> {
    let transaction = db.transaction(&[store_name], TransactionMode::ReadOnly)?;
    let store = transaction.object_store(store_name)?;
    let mut cursor_req = store.open_cursor(None, None)?;

    let mut results = Vec::new();
    while let Some(cursor) = cursor_req.await? {
        let value = serde_wasm_bindgen::from_value::<T>(cursor.value()?).unwrap();
        results.push(value);
        cursor_req = cursor.next(None)?;
    }
    Ok(results)
}

async fn get_from_store<T: DeserializeOwned>(db: &Database, store_name: &str, id: u32) -> Result<Option<T>, Error> {
    let transaction = db.transaction(&[store_name], TransactionMode::ReadOnly)?;
    let store = transaction.object_store(store_name)?;
    let req = store.get(JsValue::from(id))?;
    let js_value = req.await?;
    match js_value {
        Some(val) => {
            let value = serde_wasm_bindgen::from_value::<T>(val).unwrap();
            Ok(Some(value))
        }
        None => Ok(None),
    }
}

// --- Init ---

pub async fn init() -> Result<Database, Error> {
    let factory = Factory::new()?;
    let mut open_request = factory.open("climbing_logger", Some(5)).unwrap();

    open_request.on_upgrade_needed(|event| {
        let db = event.database().unwrap();
        let old_version = event.old_version().unwrap_or(0);

        let mut store_params = ObjectStoreParams::new();
        store_params.auto_increment(true);
        store_params.key_path(Some(KeyPath::new_single("id")));

        if old_version < 1 {
            db.create_object_store("log_types", store_params.clone()).unwrap();
            db.create_object_store("logs", store_params.clone()).unwrap();
        }
        if old_version < 2 {
            db.create_object_store("session_log_types", store_params.clone()).unwrap();
            db.create_object_store("log_sessions", store_params.clone()).unwrap();
        }
        if old_version < 3 {
            db.create_object_store("session_log_type_fields", store_params.clone()).unwrap();
        }
        if old_version < 4 {
            db.create_object_store("training_blocks", store_params.clone()).unwrap();
            db.create_object_store("scheduled_slots", store_params.clone()).unwrap();
            db.create_object_store("scheduled_session_logs", store_params.clone()).unwrap();
        }
    });

    open_request.await
}

// --- LogType CRUD ---

pub async fn add_log_type(db: &Database, log_type: &LogType) -> Result<(), Error> {
    let transaction = db.transaction(&["log_types"], TransactionMode::ReadWrite)?;
    let store = transaction.object_store("log_types")?;
    store.add(&serde_wasm_bindgen::to_value(log_type).unwrap(), None)?;
    transaction.await?;
    Ok(())
}

pub async fn delete_log_type(db: &Database, id: u32) -> Result<(), Error> {
    let transaction = db.transaction(&["log_types"], TransactionMode::ReadWrite)?;
    let store = transaction.object_store("log_types")?;
    store.delete(JsValue::from(id))?;
    transaction.await?;
    Ok(())
}

pub async fn get_all_log_types(db: &Database) -> Result<Vec<LogType>, Error> {
    get_all_from_store(db, "log_types").await
}

// --- Log CRUD ---

pub async fn add_log(db: &Database, log: &Log) -> Result<(), Error> {
    let transaction = db.transaction(&["logs"], TransactionMode::ReadWrite)?;
    let store = transaction.object_store("logs")?;
    store.add(&serde_wasm_bindgen::to_value(log).unwrap(), None)?;
    transaction.await?;
    Ok(())
}

pub async fn get_all_logs(db: &Database) -> Result<Vec<Log>, Error> {
    let mut results: Vec<Log> = get_all_from_store(db, "logs").await?;
    results.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    Ok(results)
}

pub async fn get_logs_by_type(db: &Database, log_type_id: u32) -> Result<Vec<Log>, Error> {
    let all = get_all_logs(db).await?;
    Ok(all.into_iter().filter(|l| l.log_type_id == log_type_id).collect())
}

fn get_logs_by_session_id(logs: &[Log], session_id: u32) -> Vec<Log> {
    logs.iter()
        .filter(|l| l.log_session_id == Some(session_id))
        .cloned()
        .collect()
}

pub async fn get_logs_without_session_in_range(
    db: &Database,
    start: i64,
    end: i64,
) -> Result<Vec<Log>, Error> {
    let all = get_all_logs(db).await?;
    Ok(all.into_iter()
        .filter(|l| l.log_session_id.is_none() && l.timestamp >= start && l.timestamp <= end)
        .collect())
}

// --- SessionLogType CRUD ---

pub async fn add_session_log_type(db: &Database, slt: &SessionLogType) -> Result<u32, Error> {
    let transaction = db.transaction(&["session_log_types"], TransactionMode::ReadWrite)?;
    let store = transaction.object_store("session_log_types")?;
    let req = store.add(&serde_wasm_bindgen::to_value(slt).unwrap(), None)?;
    let js_value = req.await?;
    let id = js_value.as_f64().unwrap_or(0.0) as u32;
    Ok(id)
}

pub async fn get_all_session_log_types(db: &Database) -> Result<Vec<SessionLogType>, Error> {
    get_all_from_store(db, "session_log_types").await
}

pub async fn delete_session_log_type(db: &Database, id: u32) -> Result<(), Error> {
    if let Ok(fields) = get_fields_for_template(db, id).await {
        for f in fields {
            if let Some(fid) = f.id {
                let _ = delete_field(db, fid).await;
            }
        }
    }
    let transaction = db.transaction(&["session_log_types"], TransactionMode::ReadWrite)?;
    let store = transaction.object_store("session_log_types")?;
    store.delete(JsValue::from(id))?;
    transaction.await?;
    Ok(())
}

pub async fn put_session_log_type(db: &Database, slt: &SessionLogType) -> Result<(), Error> {
    let transaction = db.transaction(&["session_log_types"], TransactionMode::ReadWrite)?;
    let store = transaction.object_store("session_log_types")?;
    store.put(&serde_wasm_bindgen::to_value(slt).unwrap(), None)?;
    transaction.await?;
    Ok(())
}

pub async fn get_session_log_type(db: &Database, id: u32) -> Result<Option<SessionLogType>, Error> {
    get_from_store(db, "session_log_types", id).await
}

// --- SessionLogTypeField CRUD ---

pub async fn add_field(db: &Database, field: &SessionLogTypeField) -> Result<u32, Error> {
    let transaction = db.transaction(&["session_log_type_fields"], TransactionMode::ReadWrite)?;
    let store = transaction.object_store("session_log_type_fields")?;
    let req = store.add(&serde_wasm_bindgen::to_value(field).unwrap(), None)?;
    let js_value = req.await?;
    let id = js_value.as_f64().unwrap_or(0.0) as u32;
    Ok(id)
}

pub async fn put_field(db: &Database, field: &SessionLogTypeField) -> Result<(), Error> {
    let transaction = db.transaction(&["session_log_type_fields"], TransactionMode::ReadWrite)?;
    let store = transaction.object_store("session_log_type_fields")?;
    store.put(&serde_wasm_bindgen::to_value(field).unwrap(), None)?;
    transaction.await?;
    Ok(())
}

pub async fn delete_field(db: &Database, id: u32) -> Result<(), Error> {
    let transaction = db.transaction(&["session_log_type_fields"], TransactionMode::ReadWrite)?;
    let store = transaction.object_store("session_log_type_fields")?;
    store.delete(JsValue::from(id))?;
    transaction.await?;
    Ok(())
}

pub async fn get_fields_for_template(db: &Database, slt_id: u32) -> Result<Vec<SessionLogTypeField>, Error> {
    let all: Vec<SessionLogTypeField> = get_all_from_store(db, "session_log_type_fields").await?;
    let mut results: Vec<_> = all.into_iter().filter(|f| f.session_log_type_id == slt_id).collect();
    results.sort_by_key(|f| f.order);
    Ok(results)
}

// --- LogSession CRUD ---

async fn add_log_session(db: &Database, session: &LogSession) -> Result<u32, Error> {
    let transaction = db.transaction(&["log_sessions"], TransactionMode::ReadWrite)?;
    let store = transaction.object_store("log_sessions")?;
    let req = store.add(&serde_wasm_bindgen::to_value(session).unwrap(), None)?;
    let js_value = req.await?;
    let id = js_value.as_f64().unwrap_or(0.0) as u32;
    Ok(id)
}

pub async fn get_all_log_sessions(db: &Database) -> Result<Vec<LogSession>, Error> {
    get_all_from_store(db, "log_sessions").await
}

pub async fn get_log_sessions_in_range(
    db: &Database,
    start: i64,
    end: i64,
) -> Result<Vec<LogSession>, Error> {
    let all = get_all_log_sessions(db).await?;
    Ok(all.into_iter().filter(|s| s.date >= start && s.date <= end).collect())
}

pub async fn create_log_session_with_logs(
    db: &Database,
    session: &LogSession,
    logs: &[Log],
) -> Result<u32, Error> {
    let session_id = add_log_session(db, session).await?;

    let transaction = db.transaction(&["logs"], TransactionMode::ReadWrite)?;
    let store = transaction.object_store("logs")?;
    for log in logs {
        let mut log = log.clone();
        log.log_session_id = Some(session_id);
        store.add(&serde_wasm_bindgen::to_value(&log).unwrap(), None)?;
    }
    transaction.await?;
    Ok(session_id)
}

// --- Day Detail ---

fn date_only(ts: i64) -> i64 {
    ts - (ts % DAY_SECS)
}

fn resolve_log_entry(
    log: &Log,
    session_log_type_id: u32,
    log_type_map: &std::collections::HashMap<u32, LogType>,
    field_map: &std::collections::HashMap<u32, std::collections::HashMap<u32, SessionLogTypeField>>,
) -> LogEntryDisplay {
    let field_title = log
        .field_id
        .and_then(|fid| {
            field_map
                .get(&session_log_type_id)
                .and_then(|inner| inner.get(&fid))
                .map(|f| f.title.clone())
        })
        .unwrap_or_else(|| {
            log_type_map
                .get(&log.log_type_id)
                .map(|lt| lt.name.clone())
                .unwrap_or_else(|| "Unknown".to_string())
        });

    let type_name = log_type_map
        .get(&log.log_type_id)
        .map(|lt| lt.name.clone())
        .unwrap_or_else(|| "Unknown".to_string());
    let type_unit = log_type_map
        .get(&log.log_type_id)
        .map(|lt| lt.unit.clone())
        .unwrap_or_default();

    LogEntryDisplay {
        field_title,
        log_type_name: type_name,
        log_type_unit: type_unit,
        value: log.value,
        timestamp: log.timestamp,
    }
}

fn build_sessionless_entries(
    sessionless: &[Log],
    log_type_map: &std::collections::HashMap<u32, LogType>,
) -> Vec<LogEntryDisplay> {
    sessionless
        .iter()
        .map(|log| {
            let type_name = log_type_map
                .get(&log.log_type_id)
                .map(|lt| lt.name.clone())
                .unwrap_or_else(|| "Unknown".to_string());
            let type_unit = log_type_map
                .get(&log.log_type_id)
                .map(|lt| lt.unit.clone())
                .unwrap_or_default();

            LogEntryDisplay {
                field_title: type_name.clone(),
                log_type_name: type_name,
                log_type_unit: type_unit,
                value: log.value,
                timestamp: log.timestamp,
            }
        })
        .collect()
}

async fn fetch_day_data(
    db: &Database,
    day_start: i64,
    day_end: i64,
) -> Result<
    (
        Vec<LogSession>,
        std::collections::HashMap<u32, Vec<Log>>,
        Vec<Log>,
        std::collections::HashMap<u32, LogType>,
        std::collections::HashMap<u32, SessionLogType>,
        std::collections::HashMap<u32, std::collections::HashMap<u32, SessionLogTypeField>>,
    ),
    Error,
> {
    let sessions = get_log_sessions_in_range(db, day_start, day_end - 1).await?;

    let all_logs = get_all_logs(db).await?;

    let mut session_logs_map = std::collections::HashMap::<u32, Vec<Log>>::new();
    for s in &sessions {
        if let Some(sid) = s.id {
            let matching = get_logs_by_session_id(&all_logs, sid);
            if !matching.is_empty() {
                session_logs_map.insert(sid, matching);
            }
        }
    }

    let sessionless: Vec<Log> = all_logs
        .into_iter()
        .filter(|l| l.log_session_id.is_none() && l.timestamp >= day_start && l.timestamp <= day_end - 1)
        .collect();

    let log_type_map: std::collections::HashMap<u32, LogType> = get_all_log_types(db)
        .await?
        .into_iter()
        .filter_map(|lt| lt.id.map(|id| (id, lt)))
        .collect();

    let template_map: std::collections::HashMap<u32, SessionLogType> = get_all_session_log_types(db)
        .await?
        .into_iter()
        .filter_map(|t| t.id.map(|id| (id, t)))
        .collect();

    let template_ids: Vec<u32> = sessions.iter().map(|s| s.session_log_type_id).collect();
    let mut field_map: std::collections::HashMap<u32, std::collections::HashMap<u32, SessionLogTypeField>> = std::collections::HashMap::new();
    for tid in &template_ids {
        if let Ok(fields) = get_fields_for_template(db, *tid).await {
            let mut inner = std::collections::HashMap::new();
            for f in fields {
                if let Some(fid) = f.id {
                    inner.insert(fid, f);
                }
            }
            field_map.insert(*tid, inner);
        }
    }

    Ok((sessions, session_logs_map, sessionless, log_type_map, template_map, field_map))
}

pub async fn load_day_detail(db: &Database, day_ts: i64) -> Result<DayDetail, Error> {
    let day_start = date_only(day_ts);
    let day_end = day_start + DAY_SECS;

    let (sessions, session_logs_map, sessionless, log_type_map, template_map, field_map) =
        fetch_day_data(db, day_start, day_end).await?;

    let sessions_with_logs: Vec<SessionWithLogs> = sessions
        .iter()
        .map(|s| {
            let template_title = template_map
                .get(&s.session_log_type_id)
                .map(|t| t.title.clone())
                .unwrap_or_else(|| "Unknown".to_string());

            let logs: Vec<LogEntryDisplay> = s
                .id
                .and_then(|sid| session_logs_map.get(&sid))
                .map(|ls| {
                    ls.iter()
                        .map(|log| resolve_log_entry(log, s.session_log_type_id, &log_type_map, &field_map))
                        .collect()
                })
                .unwrap_or_default();

            SessionWithLogs {
                session: s.clone(),
                template_title,
                logs,
            }
        })
        .collect();

    let sessionless_logs = build_sessionless_entries(&sessionless, &log_type_map);

    Ok(DayDetail {
        sessions: sessions_with_logs,
        sessionless_logs,
    })
}

// --- TrainingBlock CRUD ---

pub async fn add_training_block(db: &Database, block: &TrainingBlock) -> Result<u32, Error> {
    let transaction = db.transaction(&["training_blocks"], TransactionMode::ReadWrite)?;
    let store = transaction.object_store("training_blocks")?;
    let req = store.add(&serde_wasm_bindgen::to_value(block).unwrap(), None)?;
    let js_value = req.await?;
    Ok(js_value.as_f64().unwrap_or(0.0) as u32)
}

pub async fn put_training_block(db: &Database, block: &TrainingBlock) -> Result<(), Error> {
    let transaction = db.transaction(&["training_blocks"], TransactionMode::ReadWrite)?;
    let store = transaction.object_store("training_blocks")?;
    store.put(&serde_wasm_bindgen::to_value(block).unwrap(), None)?;
    transaction.await?;
    Ok(())
}

pub async fn get_all_training_blocks(db: &Database) -> Result<Vec<TrainingBlock>, Error> {
    get_all_from_store(db, "training_blocks").await
}

pub async fn delete_training_block(db: &Database, id: u32) -> Result<(), Error> {
    let transaction = db.transaction(&["training_blocks"], TransactionMode::ReadWrite)?;
    let store = transaction.object_store("training_blocks")?;
    store.delete(JsValue::from(id))?;
    transaction.await?;
    Ok(())
}

// --- ScheduledSlot CRUD ---

pub async fn add_scheduled_slot(db: &Database, slot: &ScheduledSlot) -> Result<u32, Error> {
    let transaction = db.transaction(&["scheduled_slots"], TransactionMode::ReadWrite)?;
    let store = transaction.object_store("scheduled_slots")?;
    let req = store.add(&serde_wasm_bindgen::to_value(slot).unwrap(), None)?;
    let js_value = req.await?;
    Ok(js_value.as_f64().unwrap_or(0.0) as u32)
}

pub async fn get_all_scheduled_slots(db: &Database) -> Result<Vec<ScheduledSlot>, Error> {
    get_all_from_store(db, "scheduled_slots").await
}

pub async fn get_slots_for_block(db: &Database, block_id: u32) -> Result<Vec<ScheduledSlot>, Error> {
    let all: Vec<ScheduledSlot> = get_all_from_store(db, "scheduled_slots").await?;
    Ok(all.into_iter().filter(|s| s.block_id == block_id).collect())
}

async fn delete_slot(db: &Database, id: u32) -> Result<(), Error> {
    let transaction = db.transaction(&["scheduled_slots"], TransactionMode::ReadWrite)?;
    let store = transaction.object_store("scheduled_slots")?;
    store.delete(JsValue::from(id))?;
    transaction.await?;
    Ok(())
}

pub async fn delete_slots_for_block(db: &Database, block_id: u32) -> Result<(), Error> {
    let slots = get_slots_for_block(db, block_id).await?;
    for s in slots {
        if let Some(sid) = s.id {
            delete_slot(db, sid).await?;
        }
    }
    Ok(())
}

// --- ScheduledSessionLog CRUD ---

pub async fn add_scheduled_session_log(db: &Database, ssl: &ScheduledSessionLog) -> Result<u32, Error> {
    let transaction = db.transaction(&["scheduled_session_logs"], TransactionMode::ReadWrite)?;
    let store = transaction.object_store("scheduled_session_logs")?;
    let req = store.add(&serde_wasm_bindgen::to_value(ssl).unwrap(), None)?;
    let js_value = req.await?;
    Ok(js_value.as_f64().unwrap_or(0.0) as u32)
}

pub async fn get_all_scheduled_session_logs(db: &Database) -> Result<Vec<ScheduledSessionLog>, Error> {
    get_all_from_store(db, "scheduled_session_logs").await
}
