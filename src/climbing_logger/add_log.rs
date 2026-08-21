use yew::prelude::*;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use crate::climbing_logger::db;
use crate::climbing_logger::models::*;

#[function_component(AddLog)]
pub fn add_log() -> Html {
    let db = use_state(|| None::<Rc<idb::Database>>);
    let log_types = use_state(|| Vec::<LogType>::new());
    let selected_type = use_state(|| None::<u32>);
    let value = use_state(|| String::new());
    let auto_timestamp = use_state(|| true);
    let manual_date = use_state(|| String::new());
    let saved = use_state(|| false);
    let error = use_state(|| None::<String>);

    {
        let db = db.clone();
        let log_types = log_types.clone();
        use_effect_with((), move |_| {
            spawn_local(async move {
                if let Ok(database) = db::init().await {
                    if let Ok(types) = db::get_all_log_types(&database).await {
                        log_types.set(types);
                    }
                    db.set(Some(Rc::new(database)));
                }
            });
        });
    }

    let on_type_select = {
        let selected_type = selected_type.clone();
        Callback::from(move |e: Event| {
            let input = e.target_unchecked_into::<HtmlInputElement>();
            let val = input.value();
            selected_type.set(if val.is_empty() { None } else { Some(val.parse().unwrap()) });
        })
    };

    let on_value_input = {
        let value = value.clone();
        Callback::from(move |e: InputEvent| {
            let input = e.target_unchecked_into::<HtmlInputElement>();
            value.set(input.value());
        })
    };

    let on_auto_timestamp = {
        let auto_timestamp = auto_timestamp.clone();
        Callback::from(move |e: Event| {
            let input = e.target_unchecked_into::<HtmlInputElement>();
            auto_timestamp.set(input.checked());
        })
    };

    let on_manual_date = {
        let manual_date = manual_date.clone();
        Callback::from(move |e: InputEvent| {
            let input = e.target_unchecked_into::<HtmlInputElement>();
            manual_date.set(input.value());
        })
    };

    let on_save = {
        let db = db.clone();
        let selected_type = selected_type.clone();
        let value = value.clone();
        let auto_timestamp = auto_timestamp.clone();
        let manual_date = manual_date.clone();
        let saved = saved.clone();
        let error = error.clone();
        Callback::from(move |_| {
            let db = db.clone();
            let saved = saved.clone();
            let error = error.clone();
            let type_id = match *selected_type {
                Some(id) => id,
                None => {
                    error.set(Some("Please select a type".into()));
                    return;
                }
            };
            let val_str = (*value).clone();
            let num_val: f64 = match val_str.parse() {
                Ok(n) => n,
                Err(_) => {
                    error.set(Some("Please enter a valid number".into()));
                    return;
                }
            };
            let auto = *auto_timestamp;
            let manual = (*manual_date).clone();

            spawn_local(async move {
                let timestamp = if auto {
                    (js_sys::Date::now() / 1000.0) as i64
                } else {
                    let datetime_str = format!("{}T00:00:00", manual);
                    let date = js_sys::Date::new(&wasm_bindgen::JsValue::from_str(&datetime_str));
                    (date.get_time() / 1000.0) as i64
                };

                if let Some(ref database) = *db {
                    let log = Log {
                        id: None,
                        log_type_id: type_id,
                        value: num_val,
                        timestamp,
                        log_session_id: None,
                        field_id: None,
                    };
                    let _ = db::add_log(database, &log).await;
                    saved.set(true);
                    error.set(None);
                }
            });
        })
    };

    let reset = {
        let selected_type = selected_type.clone();
        let value = value.clone();
        let auto_timestamp = auto_timestamp.clone();
        let manual_date = manual_date.clone();
        let saved = saved.clone();
        let error = error.clone();
        Callback::from(move |_| {
            selected_type.set(None);
            value.set(String::new());
            auto_timestamp.set(true);
            manual_date.set(String::new());
            saved.set(false);
            error.set(None);
        })
    };

    html! {
        <div style="display: flex; flex-direction: column; gap: 16px; max-width: 400px;">
            <h1 style="font-size: 1.5rem; color: #fff;">{ "Log Measurement" }</h1>
            if *saved {
                <p style="color: #4caf50;">{ "Saved!" }</p>
                <button onclick={reset}>{ "Log Another" }</button>
            } else {
                if let Some(msg) = &*error {
                    <p style="color: #ff4444;">{ msg }</p>
                }
                <select onchange={on_type_select} style="width: 100%;">
                    <option value="">{ "Select type..." }</option>
                    { for log_types.iter().map(|lt| {
                        let id_str = lt.id.map(|id| id.to_string()).unwrap_or_default();
                        let is_selected = *selected_type == lt.id;
                        html! { <option value={id_str} selected={is_selected}>{ format!("{} ({})", lt.name, lt.unit) }</option> }
                    })}
                </select>
                <input
                    type="number"
                    step="any"
                    placeholder="Value..."
                    oninput={on_value_input}
                    value={(*value).clone()}
                    style="width: 100%;"
                />
                <label style="display: flex; align-items: center; gap: 8px; color: #ccc; font-size: 0.95rem;">
                    <input
                        type="checkbox"
                        checked={*auto_timestamp}
                        onchange={on_auto_timestamp}
                    />
                    { "Auto timestamp" }
                </label>
                if !*auto_timestamp {
                    <input
                        type="date"
                        oninput={on_manual_date}
                        value={(*manual_date).clone()}
                        style="width: 100%;"
                    />
                }
                <button onclick={on_save} style="width: 100%;">{ "Save" }</button>
            }
        </div>
    }
}
