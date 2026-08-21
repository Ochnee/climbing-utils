use yew::prelude::*;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use crate::climbing_logger::db;
use crate::climbing_logger::add_log_type_form::AddLogTypeForm;
use crate::climbing_logger::search_log_types::SearchLogTypes;
use crate::climbing_logger::models::*;

#[function_component(LogTypes)]
pub fn log_types() -> Html {
    let db = use_state(|| None::<Rc<idb::Database>>);
    let log_types = use_state(|| Vec::<LogType>::new());
    let search_term = use_state(|| String::new());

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

    let on_added = {
        let db = db.clone();
        let log_types = log_types.clone();
        Callback::from(move |_| {
            let db = db.clone();
            let log_types = log_types.clone();
            spawn_local(async move {
                if let Some(ref database) = *db {
                    if let Ok(types) = db::get_all_log_types(database).await {
                        log_types.set(types);
                    }
                }
            });
        })
    };

    let on_search = {
        let search_term = search_term.clone();
        Callback::from(move |val| search_term.set(val))
    };

    let filtered = log_types.iter()
        .filter(|lt| search_term.is_empty() || lt.name.to_lowercase().contains(&search_term.to_lowercase()))
        .collect::<Vec<_>>();

    let inline_id = use_state(|| None::<u32>);
    let inline_val = use_state(|| String::new());

    html! {
        <>
            <style>{ include_str!("styling/log_types.css") }</style>
            <style>{"
                .log-inline { display: flex; align-items: center; gap: 6px; }
                .log-inline input { width: 70px; padding: 4px 8px; border: 1px solid #444; border-radius: 4px; background: #111; color: #eee; font-size: 0.85rem; outline: none; }
                .log-inline input:focus { border-color: #2a6ef5; }
                .log-inline button { padding: 4px 10px; border: none; border-radius: 4px; font-size: 0.8rem; cursor: pointer; }
                .log-btn { background: none; color: #2a6ef5; font-size: 1.1rem; cursor: pointer; border: none; padding: 4px 8px; border-radius: 4px; }
                .log-btn:hover { background: rgba(42,110,245,0.15); }
                .log-inline .save-btn { background: #2a6ef5; color: #fff; }
                .log-inline .save-btn:hover { background: #1a5ed5; }
                .log-inline .cancel-btn { background: #444; color: #ccc; }
                .log-inline .cancel-btn:hover { background: #555; }
            "}</style>
            <div class="log_types">
                <h1>{ "Log Types" }</h1>
                <div class="content">
                    <div class="list">
                        <SearchLogTypes on_search={on_search} />
                        { for filtered.iter().map(|lt| {
                            let id = lt.id;
                            let on_delete = {
                                let db = db.clone();
                                let log_types = log_types.clone();
                                Callback::from(move |_| {
                                    let db_state = db.clone();
                                    let log_types = log_types.clone();
                                    spawn_local(async move {
                                        if let Some(ref database) = *db_state {
                                            if let Some(id) = id {
                                                let _ = db::delete_log_type(database, id).await;
                                                if let Ok(types) = db::get_all_log_types(database).await {
                                                    log_types.set(types);
                                                }
                                            }
                                        }
                                    });
                                })
                            };
                            let show_inline = *inline_id == id;
                            let on_show_log = {
                                let inline_id = inline_id.clone();
                                let inline_val = inline_val.clone();
                                Callback::from(move |_| {
                                    inline_id.set(id);
                                    inline_val.set(String::new());
                                })
                            };
                            let on_inline_input = {
                                let inline_val = inline_val.clone();
                                Callback::from(move |e: InputEvent| {
                                    let input = e.target_unchecked_into::<HtmlInputElement>();
                                    inline_val.set(input.value());
                                })
                            };
                            let on_save_inline = {
                                let db = db.clone();
                                let inline_id = inline_id.clone();
                                let inline_val = inline_val.clone();
                                Callback::from(move |_| {
                                    if let Some(ref database) = *db {
                                        let val = (*inline_val).clone();
                                        if let Ok(num) = val.parse::<f64>() {
                                            if let Some(type_id) = *inline_id {
                                                let database = database.clone();
                                                spawn_local(async move {
                                                    let log = Log {
                                                        id: None,
                                                        log_type_id: type_id,
                                                        value: num,
                                                        timestamp: (js_sys::Date::now() / 1000.0) as i64,
                                                        log_session_id: None,
                                                        field_id: None,
                                                    };
                                                    let _ = db::add_log(&database, &log).await;
                                                });
                                            }
                                        }
                                    }
                                    inline_id.set(None);
                                    inline_val.set(String::new());
                                })
                            };
                            let on_cancel_inline = {
                                let inline_id = inline_id.clone();
                                let inline_val = inline_val.clone();
                                Callback::from(move |_| {
                                    inline_id.set(None);
                                    inline_val.set(String::new());
                                })
                            };
                            html! {
                                <div class="log-type-item">
                                    <div style="display: flex; align-items: center; gap: 8px;">
                                        <span>{ &lt.name }</span>
                                        <span class="unit">{ &lt.unit }</span>
                                    </div>
                                    if show_inline {
                                        <div class="log-inline">
                                            <input
                                                type="number"
                                                step="any"
                                                placeholder="value"
                                                value={(*inline_val).clone()}
                                                oninput={on_inline_input}
                                            />
                                            <button class="save-btn" onclick={on_save_inline}>{ "Save" }</button>
                                            <button class="cancel-btn" onclick={on_cancel_inline}>{ "✕" }</button>
                                        </div>
                                    } else {
                                        <button class="log-btn" onclick={on_show_log}>{ "+" }</button>
                                    }
                                    <button class="delete-btn" onclick={on_delete}>{ "✕" }</button>
                                </div>
                            }
                        }) }
                    </div>
                    if let Some(ref database) = *db {
                        <div class="add-widget">
                            <h3>{ "Add Type" }</h3>
                            <AddLogTypeForm db={Rc::clone(database)} on_added={on_added.clone()} />
                        </div>
                    }
                </div>
            </div>
        </>
    }
}
