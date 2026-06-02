use yew::prelude::*;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;
use crate::climbing_logger::db;
use crate::climbing_logger::add_log_type_form::AddLogTypeForm;
use crate::climbing_logger::search_log_types::SearchLogTypes;
use crate::climbing_logger::models::LogType;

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

    html! {
        <>
            <style>{ include_str!("styling/log_types.css") }</style>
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
                            html! {
                                <div class="log-type-item">
                                    <span>{ &lt.name }</span>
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
