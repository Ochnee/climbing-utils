use yew::prelude::*;
use yew_router::prelude::*;
use std::rc::Rc;
use std::collections::HashMap;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use crate::climbing_logger::db;
use crate::climbing_logger::models::*;
use crate::Route;

#[function_component(AddLogSession)]
pub fn add_log_session() -> Html {
    let db = use_state(|| None::<Rc<idb::Database>>);
    let log_types = use_state(|| Vec::<LogType>::new());
    let templates = use_state(|| Vec::<SessionLogType>::new());
    let selected_id = use_state(|| None::<u32>);
    let selected_template = use_state(|| None::<SessionLogType>);
    let selected_fields = use_state(|| Vec::<SessionLogTypeField>::new());
    let field_values = use_state(|| Vec::<String>::new());
    let saved = use_state(|| false);
    let schedule_template_id = use_state(|| None::<u32>);
    let schedule_date = use_state(|| None::<i64>);
    let schedule_slot_id = use_state(|| None::<u32>);

    let location = use_location().unwrap();
    let query_params: HashMap<String, String> = location.query::<HashMap<String, String>>().unwrap_or_default();

    let schedule_template_id_val = query_params.get("template_id").and_then(|v| v.parse::<u32>().ok());
    let schedule_date_val = query_params.get("date").and_then(|v| v.parse::<i64>().ok());
    let schedule_slot_id_val = query_params.get("slot_id").and_then(|v| v.parse::<u32>().ok());

    {
        let db = db.clone();
        let log_types = log_types.clone();
        let templates = templates.clone();
        let selected_id = selected_id.clone();
        let selected_template = selected_template.clone();
        let selected_fields = selected_fields.clone();
        let field_values = field_values.clone();
        let schedule_template_id = schedule_template_id.clone();
        let schedule_date = schedule_date.clone();
        let schedule_slot_id = schedule_slot_id.clone();
        use_effect_with((), move |_| {
            spawn_local(async move {
                if let Ok(database) = db::init().await {
                    if let Ok(lt) = db::get_all_log_types(&database).await { log_types.set(lt); }
                    if let Ok(t) = db::get_all_session_log_types(&database).await {
                        templates.set(t.clone());
                        if let Some(tid) = schedule_template_id_val {
                            schedule_template_id.set(Some(tid));
                            schedule_date.set(schedule_date_val);
                            schedule_slot_id.set(schedule_slot_id_val);
                            if let Ok(Some(slt)) = db::get_session_log_type(&database, tid).await {
                                selected_id.set(Some(tid));
                                selected_template.set(Some(slt.clone()));
                                if let Ok(flds) = db::get_fields_for_template(&database, tid).await {
                                    selected_fields.set(flds.clone());
                                    field_values.set(vec![String::new(); flds.len()]);
                                }
                            }
                        }
                    }
                    db.set(Some(Rc::new(database)));
                }
            });
        });
    }

    let navigator = use_navigator().unwrap();

    let on_select = {
        let db = db.clone();
        let selected_id = selected_id.clone();
        let selected_template = selected_template.clone();
        let selected_fields = selected_fields.clone();
        let field_values = field_values.clone();
        let saved = saved.clone();
        Callback::from(move |id: u32| {
            let db = db.clone();
            let selected_id = selected_id.clone();
            let selected_template = selected_template.clone();
            let selected_fields = selected_fields.clone();
            let field_values = field_values.clone();
            let saved = saved.clone();
            spawn_local(async move {
                if let Some(ref database) = *db {
                    if let Ok(Some(slt)) = db::get_session_log_type(database, id).await {
                        selected_id.set(Some(id));
                        selected_template.set(Some(slt.clone()));
                        saved.set(false);
                        if let Ok(flds) = db::get_fields_for_template(database, id).await {
                            selected_fields.set(flds.clone());
                            field_values.set(vec![String::new(); flds.len()]);
                        }
                    }
                }
            });
        })
    };

    let on_value = {
        let field_values = field_values.clone();
        Callback::from(move |(idx, val): (usize, String)| {
            let mut v = (*field_values).clone();
            if idx < v.len() {
                v[idx] = val;
                field_values.set(v);
            }
        })
    };

    let on_save = {
        let db = db.clone();
        let selected_template = selected_template.clone();
        let selected_fields = selected_fields.clone();
        let field_values = field_values.clone();
        let saved = saved.clone();
        let schedule_slot_id = schedule_slot_id.clone();
        let schedule_date = schedule_date.clone();
        let navigator = navigator.clone();
        Callback::from(move |_| {
            let db = db.clone();
            let selected_template = selected_template.clone();
            let selected_fields = selected_fields.clone();
            let field_values = field_values.clone();
            let saved = saved.clone();
            let schedule_slot_id = schedule_slot_id.clone();
            let schedule_date = schedule_date.clone();
            let navigator = navigator.clone();
            spawn_local(async move {
                if let Some(ref database) = *db {
                    if let Some(ref slt) = *selected_template {
                        let now = schedule_date.unwrap_or_else(|| (js_sys::Date::now() / 1000.0) as i64);
                        let session = LogSession {
                            id: None,
                            session_log_type_id: slt.id.unwrap_or(0),
                            date: now,
                        };
                        let logs: Vec<Log> = (*field_values).iter().enumerate().filter_map(|(i, v)| {
                            let val = v.parse::<f64>().ok()?;
                            let field = (*selected_fields).get(i)?;
                            Some(Log {
                                id: None,
                                log_type_id: field.log_type_id,
                                value: val,
                                timestamp: now,
                                log_session_id: None,
                                field_id: field.id,
                            })
                        }).collect();
                        if !logs.is_empty() {
                            let log_session_id = db::create_log_session_with_logs(database, &session, &logs).await.unwrap_or(0);
                            if let (Some(slot_id), Some(sched_date)) = (*schedule_slot_id, *schedule_date) {
                                let ssl = ScheduledSessionLog {
                                    id: None,
                                    slot_id,
                                    date: sched_date,
                                    log_session_id,
                                };
                                let _ = db::add_scheduled_session_log(database, &ssl).await;
                                navigator.push(&Route::Schedule);
                                return;
                            }
                            saved.set(true);
                        }
                    }
                }
            });
        })
    };

    let go_back = {
        let navigator = navigator.clone();
        Callback::from(move |_| {
            navigator.push(&Route::Schedule);
        })
    };

    let reset = {
        let selected_id = selected_id.clone();
        let selected_template = selected_template.clone();
        let selected_fields = selected_fields.clone();
        let field_values = field_values.clone();
        let saved = saved.clone();
        let schedule_slot_id = schedule_slot_id.clone();
        let navigator = navigator.clone();
        Callback::from(move |_| {
            if schedule_slot_id.is_some() {
                navigator.push(&Route::Schedule);
                return;
            }
            selected_id.set(None);
            selected_template.set(None);
            selected_fields.set(Vec::new());
            field_values.set(Vec::new());
            saved.set(false);
        })
    };

    let type_map: HashMap<u32, String> = log_types.iter()
        .filter_map(|lt| lt.id.map(|id| (id, lt.name.clone())))
        .collect();

    let has_template = selected_template.is_some();
    let all_filled = has_template && (*field_values).iter().all(|v| !v.is_empty());
    let is_schedule_mode = schedule_slot_id.is_some();

    html! {
        <div style="display: flex; flex-direction: column; gap: 16px;">
            <h1 style="font-size: 1.5rem; color: #fff;">
                { if is_schedule_mode { "Log Scheduled Session" } else { "Log Session" } }
            </h1>
            if *saved {
                <p style="color: #4caf50;">{ "Session saved!" }</p>
                <button onclick={reset}>{ "Log Another Session" }</button>
            } else if let Some(ref slt) = *selected_template {
                <div style="display: flex; flex-direction: column; gap: 12px; max-width: 400px;">
                    <h3 style="color: #ccc; font-size: 1.1rem; margin: 0;">{ &slt.title }</h3>
                    if is_schedule_mode {
                        <p style="color: #888; font-size: 0.85rem;">{ "Logging for scheduled session" }</p>
                    }
                    { for (*selected_fields).iter().enumerate().map(|(i, f)| {
                        let type_name = type_map.get(&f.log_type_id).map(|s| s.as_str()).unwrap_or("Unknown");
                        let val = (*field_values).get(i).cloned().unwrap_or_default();
                        let on_input = {
                            let on_value = on_value.clone();
                            Callback::from(move |e: InputEvent| {
                                let input = e.target_unchecked_into::<HtmlInputElement>();
                                on_value.emit((i, input.value()));
                            })
                        };
                        html! {
                            <div style="display: flex; flex-direction: column; gap: 4px;">
                                <label style="color: #aaa; font-size: 0.9rem;">
                                    { format!("{} ({})", f.title, type_name) }
                                </label>
                                <input
                                    type="number"
                                    step="any"
                                    placeholder={format!("Enter {}...", type_name)}
                                    value={val}
                                    oninput={on_input}
                                    style="width: 100%;"
                                />
                            </div>
                        }
                    })}
                    <button onclick={on_save} disabled={!all_filled} style="width: 100%;">{ "Save Session" }</button>
                    <button onclick={reset} style="width: 100%; background: #444;">
                        { if is_schedule_mode { "Back to Schedule" } else { "Cancel" } }
                    </button>
                </div>
            } else if is_schedule_mode {
                if schedule_template_id.is_some() {
                    <p style="color: #888;">{ "Loading template..." }</p>
                } else {
                    <p style="color: #b33;">{ "No template specified for this scheduled session." }</p>
                    <button onclick={go_back} style="width: fit-content;">{ "Back to Schedule" }</button>
                }
            } else {
                <div style="display: flex; flex-direction: column; gap: 4px; max-width: 400px;">
                    <span style="color: #aaa; font-size: 0.9rem;">{ "Choose a template:" }</span>
                    { for templates.iter().map(|t| {
                        let tid = t.id;
                        let on_click = {
                            let on_select = on_select.clone();
                            Callback::from(move |_| { if let Some(id) = tid { on_select.emit(id); } })
                        };
                        html! {
                            <div
                                onclick={on_click}
                                style="padding: 12px 16px; background: #1a1a1a; border-radius: 8px; cursor: pointer; border: 1px solid transparent;"
                            >
                                <span style="color: #eee; font-size: 1rem;">{ &t.title }</span>
                            </div>
                        }
                    })}
                    if templates.is_empty() {
                        <p style="color: #888;">{ "No templates yet. Create one first." }</p>
                    }
                </div>
            }
        </div>
    }
}
