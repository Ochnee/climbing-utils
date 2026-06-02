use idb::*;
use wasm_bindgen::JsValue;
use super::models::*;
use serde_wasm_bindgen;

pub async fn init() -> Result<Database, Error> {
    let factory = Factory::new()?;
    let mut open_request = factory.open("climbing_logger", Some(1)).unwrap();

    open_request.on_upgrade_needed(|event| {
        let db = event.database().unwrap();

        let mut store_params = ObjectStoreParams::new();
        store_params.auto_increment(true);
        store_params.key_path(Some(KeyPath::new_single("id")));

        db.create_object_store("log_types", store_params.clone()).unwrap();
        db.create_object_store("logs", store_params.clone()).unwrap();
    });

    open_request.await
}

pub async fn add_log_type(db : &Database, log_type: &LogType) -> Result<(), Error> {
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

pub async fn get_all_log_types (db : &Database) -> Result<Vec<LogType>, Error> {
    let transaction = db.transaction(&["log_types"], TransactionMode::ReadOnly)?;
    let store = transaction.object_store("log_types")?;
    let mut req = store.open_cursor(None, None)?;

    let mut results = Vec::new();
    //iterate cursor
    while let Some(cursor) = req.await? {
        let value = serde_wasm_bindgen::from_value::<LogType>(cursor.value()?).unwrap();
        results.push(value);
        req = cursor.next(None)?;
    }

    Ok(results)
}