use yew::prelude::*;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use crate::climbing_logger::db;
use crate::climbing_logger::models::*;

#[function_component(SessionLogTypes)]
pub fn session_log_types() -> Html {
    let db = use_state(|| None::<Rc<idb::Database>>);
    let templates = use_state(|| Vec::<SessionLogType>::new());
    let log_types = use_state(|| Vec::<LogType>::new());
    let editing_id = use_state(|| None::<u32>);
    let title = use_state(|| String::new());
    let fields = use_state(|| Vec::<(String, u32, Option<u32>)>::new());
    let add_title = use_state(|| String::new());
    let add_type = use_state(|| None::<u32>);
    let form_key = use_state(|| 0u64);
    let select_ref = use_node_ref();

    {
        let db = db.clone();
        let templates = templates.clone();
        let log_types = log_types.clone();
        let add_type = add_type.clone();
        use_effect_with((), move |_| {
            spawn_local(async move {
                if let Ok(database) = db::init().await {
                    if let Ok(t) = db::get_all_session_log_types(&database).await { templates.set(t); }
                    if let Ok(lt) = db::get_all_log_types(&database).await { 
                        if add_type.is_none() {
                            if let Some(first) = lt.first().and_then(|t| t.id) {
                                add_type.set(Some(first));
                            }
                        }
                        log_types.set(lt);
                    }
                    db.set(Some(Rc::new(database)));
                }
            });
        });
    }

    let reload_templates = {
        let db = db.clone();
        let templates = templates.clone();
        Callback::from(move |_| {
            let db = db.clone();
            let templates = templates.clone();
            spawn_local(async move {
                if let Some(ref database) = *db {
                    if let Ok(t) = db::get_all_session_log_types(database).await {
                        templates.set(t);
                    }
                }
            });
        })
    };

    let start_new = {
        let editing_id = editing_id.clone();
        let title = title.clone();
        let fields = fields.clone();
        Callback::from(move |_| {
            editing_id.set(None);
            title.set(String::new());
            fields.set(Vec::new());
        })
    };

    let on_edit = {
        let db = db.clone();
        let editing_id = editing_id.clone();
        let title = title.clone();
        let fields = fields.clone();
        Callback::from(move |id: u32| {
            let db = db.clone();
            let editing_id = editing_id.clone();
            let title = title.clone();
            let fields = fields.clone();
            spawn_local(async move {
                if let Some(ref database) = *db {
                    if let Ok(Some(slt)) = db::get_session_log_type(database, id).await {
                        editing_id.set(slt.id);
                        title.set(slt.title);
                        if let Ok(flds) = db::get_fields_for_template(database, id).await {
                            let flds: Vec<(String, u32, Option<u32>)> = flds.iter()
                                .map(|f| (f.title.clone(), f.log_type_id, f.id))
                                .collect();
                            fields.set(flds);
                        }
                    }
                }
            });
        })
    };

    let on_delete = {
        let db = db.clone();
        let templates = templates.clone();
        Callback::from(move |id: u32| {
            let db = db.clone();
            let templates = templates.clone();
            spawn_local(async move {
                if let Some(ref database) = *db {
                    let _ = db::delete_session_log_type(database, id).await;
                    if let Ok(t) = db::get_all_session_log_types(database).await {
                        templates.set(t);
                    }
                }
            });
        })
    };

    let on_title = {
        let title = title.clone();
        Callback::from(move |e: InputEvent| {
            let input = e.target_unchecked_into::<HtmlInputElement>();
            title.set(input.value());
        })
    };

    let on_add_title = {
        let add_title = add_title.clone();
        Callback::from(move |e: InputEvent| {
            let input = e.target_unchecked_into::<HtmlInputElement>();
            add_title.set(input.value());
        })
    };

    let on_add_type = {
        let add_type = add_type.clone();
        Callback::from(move |e: Event| {
            let input = e.target_unchecked_into::<web_sys::HtmlSelectElement>();
            let val = input.value();
            add_type.set(if val.is_empty() { None } else { Some(val.parse().unwrap()) });
        })
    };

    let on_add_field = {
        let fields = fields.clone();
        let add_title = add_title.clone();
        let add_type = add_type.clone();
        Callback::from(move |_| {
            if let Some(type_id) = *add_type {
                let mut f = (*fields).clone();
                f.push(((*add_title).clone(), type_id, None));
                fields.set(f);
                add_title.set(String::new());
            }
        })
    };

    {
        let select_ref = select_ref.clone();
        let add_type = add_type.clone();
        use_effect_with(*add_type, move |at| {
            if let Some(el) = select_ref.cast::<web_sys::HtmlSelectElement>() {
                el.set_value(&at.map(|id| id.to_string()).unwrap_or_default());
            }
        });
    }

    let on_move_field = {
        let fields = fields.clone();
        Callback::from(move |(idx, dir): (usize, i32)| {
            let mut f = (*fields).clone();
            let new_idx = idx as i32 + dir;
            if new_idx >= 0 && new_idx < f.len() as i32 {
                f.swap(idx, new_idx as usize);
                fields.set(f);
            }
        })
    };

    let on_remove_field = {
        let fields = fields.clone();
        Callback::from(move |idx: usize| {
            let mut f = (*fields).clone();
            f.remove(idx);
            fields.set(f);
        })
    };

    let on_save = {
        let db = db.clone();
        let editing_id = editing_id.clone();
        let title = title.clone();
        let fields = fields.clone();
        let reload = reload_templates.clone();
        let form_key = form_key.clone();
        Callback::from(move |_| {
            if title.is_empty() || fields.is_empty() { return; }
            let db = db.clone();
            let editing_id = editing_id.clone();
            let title = title.clone();
            let fields = fields.clone();
            let reload = reload.clone();
            let form_key = form_key.clone();
            spawn_local(async move {
                if let Some(ref database) = *db {
                    let slt_id = if let Some(eid) = *editing_id {
                        let slt = SessionLogType { id: Some(eid), title: (*title).clone() };
                        if let Err(e) = db::put_session_log_type(database, &slt).await {
                            web_sys::console::error_1(&format!("Save error: {:?}", e).into());
                            return;
                        }
                        eid
                    } else {
                        let slt = SessionLogType { id: None, title: (*title).clone() };
                        match db::add_session_log_type(database, &slt).await {
                            Ok(id) => id,
                            Err(e) => {
                                web_sys::console::error_1(&format!("Save error: {:?}", e).into());
                                return;
                            }
                        }
                    };

                    let old_field_ids: Vec<u32> = match db::get_fields_for_template(database, slt_id).await {
                        Ok(flds) => flds.iter().filter_map(|f| f.id).collect(),
                        Err(_) => Vec::new(),
                    };

                    for (i, (t, type_id, field_id)) in (*fields).iter().enumerate() {
                        let f = SessionLogTypeField {
                            id: *field_id,
                            session_log_type_id: slt_id,
                            title: t.clone(),
                            log_type_id: *type_id,
                            order: i as u32,
                        };
                        if field_id.is_some() {
                            let _ = db::put_field(database, &f).await;
                        } else {
                            let _ = db::add_field(database, &f).await;
                        }
                    }

                    for old_id in &old_field_ids {
                        if !(*fields).iter().any(|(_, _, fid)| *fid == Some(*old_id)) {
                            let _ = db::delete_field(database, *old_id).await;
                        }
                    }

                    editing_id.set(None);
                    title.set(String::new());
                    fields.set(Vec::new());
                    form_key.set(*form_key + 1);
                    reload.emit(());
                }
            });
        })
    };

    let has_fields = !fields.is_empty();
    let type_map: std::collections::HashMap<u32, String> = log_types.iter()
        .filter_map(|lt| lt.id.map(|id| (id, lt.name.clone())))
        .collect();

    html! {
        <div style="display: flex; flex-direction: column; gap: 16px;">
            <style>{"
                @media (max-width: 500px) {
                    .slt-left, .slt-right { min-width: 100% !important; }
                }
            "}</style>
            <h1 style="font-size: 1.5rem; color: #fff;">{ "Session Templates" }</h1>
            <div style="display: flex; gap: 24px; flex-wrap: wrap;">
                <div class="slt-left" style="flex: 1; min-width: 280px; display: flex; flex-direction: column; gap: 4px;">
                    <span style="color: #aaa; font-size: 0.9rem;">{ "Saved Templates" }</span>
                    { for templates.iter().map(|t| {
                        let tid = t.id;
                        let on_edit = on_edit.clone();
                        let on_del = on_delete.clone();
                        let edit_cb = Callback::from(move |_| { if let Some(id) = tid { on_edit.emit(id); } });
                        let del_cb = Callback::from(move |_| { if let Some(id) = tid { on_del.emit(id); } });
                        html! {
                            <div style="display: flex; align-items: center; justify-content: space-between; padding: 10px 12px; background: #1a1a1a; border-radius: 8px;">
                                <span style="color: #eee;">{ &t.title }</span>
                                <div style="display: flex; gap: 6px;">
                                    <button onclick={edit_cb} style="padding: 4px 10px; font-size: 0.8rem;">{ "Edit" }</button>
                                    <button onclick={del_cb} style="padding: 4px 10px; font-size: 0.8rem; background: #b33;">{ "Delete" }</button>
                                </div>
                            </div>
                        }
                    })}

                    if templates.is_empty() {
                        <p style="color: #888; font-size: 0.9rem;">{ "No templates yet. Create one on the right." }</p>
                    }
                </div>

                <div class="slt-right" style="flex: 1; min-width: 320px; display: flex; flex-direction: column; gap: 12px; padding: 16px; background: #1a1a1a; border-radius: 12px;">
                    <h3 style="color: #ccc; font-size: 1rem; margin: 0; display: flex; align-items: center; gap: 8px;">
                        { if editing_id.is_some() { "Edit Template" } else { "New Template" } }
                        if editing_id.is_some() {
                            <button onclick={start_new} style="padding: 4px 10px; font-size: 0.8rem;">{ "New" }</button>
                        }
                    </h3>

                    <input
                        key={*form_key}
                        placeholder="Template title..."
                        value={(*title).clone()}
                        oninput={on_title}
                        style="width: 100%;"
                    />

                    <div style="border-top: 1px solid #333; margin: 4px 0 8px 0;"></div>

                    <div style="display: flex; gap: 8px; align-items: center; flex-wrap: wrap;">
                        <input
                            placeholder="Field label..."
                            value={(*add_title).clone()}
                            oninput={on_add_title}
                            style="flex: 1; min-width: 120px;"
                        />
                        <select ref={select_ref} onchange={on_add_type} style="flex: 1; min-width: 120px;">
                            <option value="">{ "Type..." }</option>
                            { for log_types.iter().map(|lt| {
                                let id_str = lt.id.unwrap_or(0).to_string();
                                html! { <option value={id_str}>{ &lt.name }</option> }
                            })}
                        </select>
                        <button onclick={on_add_field} style="padding: 10px 16px;">{ "Add" }</button>
                    </div>

                    <div style="display: flex; flex-direction: column; gap: 4px;">
                        <span style="color: #aaa; font-size: 0.85rem;">{ "Fields" }</span>
                        { for (*fields).iter().enumerate().map(|(i, (t, type_id, _))| {
                            let type_name = type_map.get(type_id).map(|s| s.as_str()).unwrap_or("Unknown");
                            let can_up = i > 0;
                            let can_down = i < fields.len() - 1;
                            let move_up = {
                                let on_move = on_move_field.clone();
                                Callback::from(move |_| on_move.emit((i, -1)))
                            };
                            let move_down = {
                                let on_move = on_move_field.clone();
                                Callback::from(move |_| on_move.emit((i, 1)))
                            };
                            let remove = {
                                let on_remove = on_remove_field.clone();
                                Callback::from(move |_| on_remove.emit(i))
                            };
                            html! {
                                <div style="display: flex; align-items: center; gap: 6px; padding: 6px 8px; background: #292929; border-radius: 6px;">
                                    <span style="min-width: 16px; color: #888; font-size: 0.85rem;">{ (i + 1).to_string() }</span>
                                    <span style="flex: 1; color: #eee;">{ t }</span>
                                    <span style="color: #888; font-size: 0.85rem;">{ type_name }</span>
                                    <button disabled={!can_up} onclick={move_up} style="padding: 2px 8px; font-size: 0.8rem; background: #444;">{ "↑" }</button>
                                    <button disabled={!can_down} onclick={move_down} style="padding: 2px 8px; font-size: 0.8rem; background: #444;">{ "↓" }</button>
                                    <button onclick={remove} style="padding: 2px 8px; font-size: 0.8rem; background: #b33;">{ "✕" }</button>
                                </div>
                            }
                        })}
                        if !has_fields {
                            <p style="color: #666; font-size: 0.85rem;">{ "No fields yet. Add one above." }</p>
                        }
                    </div>

                    <div style="border-top: 1px solid #333; margin: 12px 0 8px 0;"></div>

                    <button onclick={on_save} disabled={title.is_empty() || !has_fields}
                        style={format!("width: 100%; margin-top: 0px; padding: 10px 20px; border: none; border-radius: 8px; font-size: 0.95rem; cursor: {}; background: {}; color: #fff;",
                            if title.is_empty() || !has_fields { "not-allowed" } else { "pointer" },
                            if title.is_empty() || !has_fields { "#333" } else { "#2a6ef5" }
                        )}>
                        { if editing_id.is_some() { "Update Template" } else { "Save Template" } }
                    </button>
                </div>
            </div>
        </div>
    }
}
