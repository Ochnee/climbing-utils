use yew::prelude::*;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use crate::climbing_logger::db;
use crate::climbing_logger::models::*;

const DAY_NAMES: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

fn ts_from_date_string(s: &str) -> i64 {
    let parts: Vec<&str> = s.split('-').collect();
    if parts.len() == 3 {
        let y = parts[0].parse::<u32>().unwrap_or(0);
        let m = parts[1].parse::<i32>().unwrap_or(1);
        let d = parts[2].parse::<i32>().unwrap_or(1);
        js_sys::Date::new_with_year_month_day(y, m - 1, d).get_time() as i64 / 1000
    } else {
        0
    }
}

fn date_string_from_ts(ts: i64) -> String {
    let d = js_sys::Date::new(&wasm_bindgen::JsValue::from_f64(ts as f64 * 1000.0));
    let y = d.get_full_year();
    let m = d.get_month() + 1;
    let day = d.get_date();
    format!("{:04}-{:02}-{:02}", y, m, day)
}

#[derive(Clone)]
struct DaySlotState {
    day_of_week: u8,
    template_id: Option<u32>,
    notes: String,
}

#[function_component(TrainingBlocks)]
pub fn training_blocks() -> Html {
    let db = use_state(|| None::<Rc<idb::Database>>);
    let blocks = use_state(|| Vec::<TrainingBlock>::new());
    let templates = use_state(|| Vec::<SessionLogType>::new());
    let editing_id = use_state(|| None::<u32>);
    let title = use_state(|| String::new());
    let start_date_str = use_state(|| String::new());
    let end_date_str = use_state(|| String::new());
    let weeks = use_state(|| vec![vec![None::<DaySlotState>; 7]]);
    let selected_week = use_state(|| 0usize);
    let block_color = use_state(|| "#2a6ef5".to_string());

    {
        let db = db.clone();
        let blocks = blocks.clone();
        let templates = templates.clone();
        use_effect_with((), move |_| {
            spawn_local(async move {
                if let Ok(database) = db::init().await {
                    if let Ok(b) = db::get_all_training_blocks(&database).await { blocks.set(b); }
                    if let Ok(t) = db::get_all_session_log_types(&database).await { templates.set(t); }
                    db.set(Some(Rc::new(database)));
                }
            });
        });
    }

    let reload_blocks = {
        let db = db.clone();
        let blocks = blocks.clone();
        Callback::from(move |_| {
            let db = db.clone();
            let blocks = blocks.clone();
            spawn_local(async move {
                if let Some(ref database) = *db {
                    if let Ok(b) = db::get_all_training_blocks(database).await {
                        blocks.set(b);
                    }
                }
            });
        })
    };

    let start_new = {
        let editing_id = editing_id.clone();
        let title = title.clone();
        let start_date_str = start_date_str.clone();
        let end_date_str = end_date_str.clone();
        let weeks = weeks.clone();
        let selected_week = selected_week.clone();
        let block_color = block_color.clone();
        Callback::from(move |_| {
            editing_id.set(None);
            title.set(String::new());
            start_date_str.set(String::new());
            end_date_str.set(String::new());
            weeks.set(vec![vec![None; 7]]);
            selected_week.set(0);
            block_color.set("#2a6ef5".to_string());
        })
    };

    let on_edit = {
        let db = db.clone();
        let editing_id = editing_id.clone();
        let title = title.clone();
        let start_date_str = start_date_str.clone();
        let end_date_str = end_date_str.clone();
        let weeks = weeks.clone();
        let selected_week = selected_week.clone();
        let block_color = block_color.clone();
        Callback::from(move |id: u32| {
            let db = db.clone();
            let editing_id = editing_id.clone();
            let title = title.clone();
            let start_date_str = start_date_str.clone();
            let end_date_str = end_date_str.clone();
            let weeks = weeks.clone();
            let selected_week = selected_week.clone();
            let block_color = block_color.clone();
            spawn_local(async move {
                if let Some(ref database) = *db {
                    let all = db::get_all_training_blocks(database).await.unwrap_or_default();
                    if let Some(block) = all.into_iter().find(|b| b.id == Some(id)) {
                        editing_id.set(block.id);
                        title.set(block.title.clone());
                        start_date_str.set(date_string_from_ts(block.start_date));
                        end_date_str.set(date_string_from_ts(block.end_date));
                        block_color.set(block.color.clone());
                        if let Ok(slots) = db::get_slots_for_block(database, id).await {
                            let wc = block.week_count.max(1) as usize;
                            let mut ws: Vec<Vec<Option<DaySlotState>>> = vec![vec![None; 7]; wc];
                            for s in slots {
                                let wi = s.week_index as usize;
                                let dow = s.day_of_week as usize;
                                if wi < wc && dow < 7 {
                                    ws[wi][dow] = Some(DaySlotState {
                                        day_of_week: s.day_of_week,
                                        template_id: Some(s.session_log_type_id),
                                        notes: s.notes.clone(),
                                    });
                                }
                            }
                            weeks.set(ws);
                            selected_week.set(0);
                        }
                    }
                }
            });
        })
    };

    let on_delete = {
        let db = db.clone();
        let blocks = blocks.clone();
        Callback::from(move |id: u32| {
            let db = db.clone();
            let blocks = blocks.clone();
            spawn_local(async move {
                if let Some(ref database) = *db {
                    let _ = db::delete_slots_for_block(database, id).await;
                    let _ = db::delete_training_block(database, id).await;
                    if let Ok(b) = db::get_all_training_blocks(database).await {
                        blocks.set(b);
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

    let on_start_date = {
        let start_date_str = start_date_str.clone();
        Callback::from(move |e: InputEvent| {
            let input = e.target_unchecked_into::<HtmlInputElement>();
            start_date_str.set(input.value());
        })
    };

    let on_end_date = {
        let end_date_str = end_date_str.clone();
        Callback::from(move |e: InputEvent| {
            let input = e.target_unchecked_into::<HtmlInputElement>();
            end_date_str.set(input.value());
        })
    };

    let on_day_template = {
        let weeks = weeks.clone();
        let selected_week = selected_week.clone();
        Callback::from(move |(dow, tid): (usize, u32)| {
            let mut ws = (*weeks).clone();
            let sw = *selected_week;
            if sw < ws.len() {
                if let Some(ref mut state) = ws[sw][dow] {
                    state.template_id = Some(tid);
                } else {
                    ws[sw][dow] = Some(DaySlotState {
                        day_of_week: dow as u8,
                        template_id: Some(tid),
                        notes: String::new(),
                    });
                }
                weeks.set(ws);
            }
        })
    };

    let on_day_notes = {
        let weeks = weeks.clone();
        let selected_week = selected_week.clone();
        Callback::from(move |(dow, notes): (usize, String)| {
            let mut ws = (*weeks).clone();
            let sw = *selected_week;
            if sw < ws.len() {
                if let Some(ref mut state) = ws[sw][dow] {
                    state.notes = notes;
                } else if !notes.is_empty() {
                    ws[sw][dow] = Some(DaySlotState {
                        day_of_week: dow as u8,
                        template_id: None,
                        notes,
                    });
                }
                weeks.set(ws);
            }
        })
    };

    let on_select_week = {
        let selected_week = selected_week.clone();
        Callback::from(move |i: usize| selected_week.set(i))
    };

    let on_add_week = {
        let weeks = weeks.clone();
        let selected_week = selected_week.clone();
        Callback::from(move |_| {
            let mut ws = (*weeks).clone();
            ws.push(vec![None; 7]);
            weeks.set(ws);
            selected_week.set((*weeks).len() - 1);
        })
    };

    let on_remove_week = {
        let weeks = weeks.clone();
        let selected_week = selected_week.clone();
        Callback::from(move |_| {
            let mut ws = (*weeks).clone();
            if ws.len() > 1 {
                ws.pop();
                weeks.set(ws);
                if *selected_week >= (*weeks).len() {
                    selected_week.set((*weeks).len() - 1);
                }
            }
        })
    };

    let on_save = {
        let db = db.clone();
        let editing_id = editing_id.clone();
        let title = title.clone();
        let start_date_str = start_date_str.clone();
        let end_date_str = end_date_str.clone();
        let weeks = weeks.clone();
        let block_color = block_color.clone();
        let reload = reload_blocks.clone();
        let start_new_cb = start_new.clone();
        Callback::from(move |_| {
            if title.is_empty() || start_date_str.is_empty() || end_date_str.is_empty() { return; }
            let db = db.clone();
            let editing_id = editing_id.clone();
            let title = title.clone();
            let start_date_str = start_date_str.clone();
            let end_date_str = end_date_str.clone();
            let weeks = weeks.clone();
            let block_color = block_color.clone();
            let reload = reload.clone();
            let start_new_cb = start_new_cb.clone();
            spawn_local(async move {
                if let Some(ref database) = *db {
                    let start_ts = ts_from_date_string(&start_date_str);
                    let end_ts = ts_from_date_string(&end_date_str);
                    let wc = (*weeks).len() as u8;
                    let block_id = if let Some(eid) = *editing_id {
                        let block = TrainingBlock {
                            id: Some(eid),
                            title: (*title).clone(),
                            start_date: start_ts,
                            end_date: end_ts,
                            color: (*block_color).clone(),
                            week_count: wc,
                        };
                        let _ = db::put_training_block(database, &block).await;
                        let _ = db::delete_slots_for_block(database, eid).await;
                        eid
                    } else {
                        let block = TrainingBlock {
                            id: None,
                            title: (*title).clone(),
                            start_date: start_ts,
                            end_date: end_ts,
                            color: (*block_color).clone(),
                            week_count: wc,
                        };
                        db::add_training_block(database, &block).await.unwrap_or(0)
                    };

                    for (wi, week) in (*weeks).iter().enumerate() {
                        for state_opt in week.iter() {
                            if let Some(state) = state_opt {
                                if let Some(tid) = state.template_id {
                                    let slot = ScheduledSlot {
                                        id: None,
                                        block_id,
                                        day_of_week: state.day_of_week,
                                        session_log_type_id: tid,
                                        notes: state.notes.clone(),
                                        week_index: wi as u8,
                                    };
                                    let _ = db::add_scheduled_slot(database, &slot).await;
                                }
                            }
                        }
                    }

                    start_new_cb.emit(());
                    reload.emit(());
                }
            });
        })
    };

    html! {
        <div style="display: flex; flex-direction: column; gap: 16px;">
            <style>{"
                @media (max-width: 500px) {
                    .tb-left, .tb-right { min-width: 100% !important; }
                }
                .tb-day-row { display: grid; grid-template-columns: 80px 1fr 1fr; gap: 8px; align-items: center; }
                @media (max-width: 500px) {
                    .tb-day-row { grid-template-columns: 60px 1fr; }
                    .tb-day-row .tb-notes { grid-column: 1 / -1; }
                }
            "}</style>
            <h1 style="font-size: 1.5rem; color: #fff;">{ "Training Blocks" }</h1>
            <div style="display: flex; gap: 24px; flex-wrap: wrap;">
                <div class="tb-left" style="flex: 1; min-width: 280px; display: flex; flex-direction: column; gap: 4px;">
                    <span style="color: #aaa; font-size: 0.9rem;">{ "Saved Blocks" }</span>
                    { for (*blocks).iter().map(|b| {
                        let bid = b.id;
                        let on_edit = on_edit.clone();
                        let on_del = on_delete.clone();
                        let edit_cb = Callback::from(move |_| { if let Some(id) = bid { on_edit.emit(id); } });
                        let del_cb = Callback::from(move |_| { if let Some(id) = bid { on_del.emit(id); } });
                        let date_label = format!("{} – {}", date_string_from_ts(b.start_date), date_string_from_ts(b.end_date));
                        html! {
                            <div style="display: flex; align-items: center; justify-content: space-between; padding: 10px 12px; background: #1a1a1a; border-radius: 8px;">
                                <div style="display: flex; flex-direction: column; gap: 2px;">
                                    <div style="display: flex; align-items: center; gap: 8px;">
                                        <span style={format!("display: inline-block; width: 12px; height: 12px; border-radius: 50%; background: {}; flex-shrink: 0;", b.color)} />
                                        <span style="color: #eee;">{ &b.title }</span>
                                    </div>
                                    <span style="color: #888; font-size: 0.8rem; margin-left: 20px;">{ date_label }</span>
                                </div>
                                <div style="display: flex; gap: 6px;">
                                    <button onclick={edit_cb} style="padding: 4px 10px; font-size: 0.8rem;">{ "Edit" }</button>
                                    <button onclick={del_cb} style="padding: 4px 10px; font-size: 0.8rem; background: #b33;">{ "Delete" }</button>
                                </div>
                            </div>
                        }
                    })}
                    if blocks.is_empty() {
                        <p style="color: #888; font-size: 0.9rem;">{ "No blocks yet. Create one on the right." }</p>
                    }
                </div>

                <div class="tb-right" style="flex: 1; min-width: 380px; display: flex; flex-direction: column; gap: 12px; padding: 16px; background: #1a1a1a; border-radius: 12px;">
                    <h3 style="color: #ccc; font-size: 1rem; margin: 0; display: flex; align-items: center; gap: 8px;">
                        { if editing_id.is_some() { "Edit Block" } else { "New Block" } }
                        if editing_id.is_some() {
                            <button onclick={let cb = start_new.clone(); Callback::from(move |_| cb.emit(()))} style="padding: 4px 10px; font-size: 0.8rem;">{ "New" }</button>
                        }
                    </h3>

                    <input
                        placeholder="Block title..."
                        value={(*title).clone()}
                        oninput={on_title}
                        style="width: 100%;"
                    />
                    <div style="display: flex; gap: 8px; flex-wrap: wrap;">
                        <div style="flex: 1; display: flex; flex-direction: column; gap: 4px; min-width: 140px;">
                            <span style="color: #888; font-size: 0.8rem;">{ "Start date" }</span>
                            <input
                                type="date"
                                value={(*start_date_str).clone()}
                                oninput={on_start_date}
                                style="width: 100%;"
                            />
                        </div>
                        <div style="flex: 1; display: flex; flex-direction: column; gap: 4px; min-width: 140px;">
                            <span style="color: #888; font-size: 0.8rem;">{ "End date" }</span>
                            <input
                                type="date"
                                value={(*end_date_str).clone()}
                                oninput={on_end_date}
                                style="width: 100%;"
                            />
                        </div>
                        <div style="display: flex; flex-direction: column; gap: 4px; min-width: 60px;">
                            <span style="color: #888; font-size: 0.8rem;">{ "Color" }</span>
                            <input
                                type="color"
                                value={(*block_color).clone()}
                                oninput={let bc = block_color.clone(); Callback::from(move |e: InputEvent| { let input = e.target_unchecked_into::<web_sys::HtmlInputElement>(); bc.set(input.value()); })}
                                style="width: 48px; height: 38px; padding: 2px; border: none; cursor: pointer;"
                            />
                        </div>
                    </div>

                    <div style="border-top: 1px solid #333; margin: 4px 0 8px 0;"></div>
                    <span style="color: #aaa; font-size: 0.9rem;">{ "Weekly Schedules" }</span>

                    <div style="display: flex; align-items: center; gap: 4px; flex-wrap: wrap;">
                        { for (0..(*weeks).len()).map(|wi| {
                            let is_active = wi == *selected_week;
                            let on_click = {
                                let cb = on_select_week.clone();
                                Callback::from(move |_| cb.emit(wi))
                            };
                            html! {
                                <button onclick={on_click} style={format!(
                                    "padding: 4px 12px; font-size: 0.85rem; border: none; border-radius: 6px; cursor: pointer; background: {}; color: {};",
                                    if is_active { "#2a6ef5" } else { "#333" },
                                    if is_active { "#fff" } else { "#ccc" },
                                )}>
                                    { format!("Week {}", wi + 1) }
                                </button>
                            }
                        })}
                        <button onclick={on_add_week} style="padding: 4px 10px; font-size: 0.8rem;">{ "+ Add Week" }</button>
                        if (*weeks).len() > 1 {
                            <button onclick={on_remove_week} style="padding: 4px 10px; font-size: 0.8rem; background: #b33;">{ "− Remove" }</button>
                        }
                    </div>

                    <div style="display: flex; flex-direction: column; gap: 6px;">
                        { for (0..7).map(|i| {
                            let sw = *selected_week;
                            let day_states = &(*weeks)[if sw < (*weeks).len() { sw } else { 0 }];
                            let has_slot = day_states[i].is_some();
                            let slot_template_id = day_states[i].as_ref().and_then(|s| s.template_id);
                            let slot_notes = day_states[i].as_ref().map(|s| s.notes.clone()).unwrap_or_default();
                            let on_tpl_change = {
                                let on_day_template = on_day_template.clone();
                                Callback::from(move |e: Event| {
                                    let sel = e.target_unchecked_into::<web_sys::HtmlSelectElement>();
                                    let val = sel.value();
                                    if let Ok(tid) = val.parse::<u32>() {
                                        on_day_template.emit((i, tid));
                                    }
                                })
                            };
                            let on_notes_input = {
                                let on_day_notes = on_day_notes.clone();
                                Callback::from(move |e: InputEvent| {
                                    let input = e.target_unchecked_into::<HtmlInputElement>();
                                    on_day_notes.emit((i, input.value()));
                                })
                            };
                            html! {
                                <div class="tb-day-row" style={format!(
                                    "padding: 8px 10px; background: {}; border-radius: 6px;",
                                    if has_slot { "#292929" } else { "#222" }
                                )}>
                                    <span style="color: #ccc; font-size: 0.9rem; font-weight: {};">{ DAY_NAMES[i] }</span>
                                    <select
                                        value={slot_template_id.map(|id| id.to_string()).unwrap_or_default()}
                                        onchange={on_tpl_change}
                                        style="width: 100%;"
                                    >
                                        <option value="">{ "—" }</option>
                                        { for templates.iter().map(|t| {
                                            let id_str = t.id.unwrap_or(0).to_string();
                                            html! { <option value={id_str} selected={slot_template_id == t.id}>{ &t.title }</option> }
                                        })}
                                    </select>
                                    <input
                                        class="tb-notes"
                                        placeholder="Notes (optional)"
                                        value={slot_notes}
                                        oninput={on_notes_input}
                                        style="width: 100%;"
                                    />
                                </div>
                            }
                        })}
                    </div>

                    <div style="border-top: 1px solid #333; margin: 12px 0 8px 0;"></div>

                    <button onclick={on_save}
                        disabled={title.is_empty() || start_date_str.is_empty() || end_date_str.is_empty()}
                        style={format!("width: 100%; padding: 10px 20px; border: none; border-radius: 8px; font-size: 0.95rem; cursor: {}; background: {}; color: #fff;",
                            if title.is_empty() || start_date_str.is_empty() || end_date_str.is_empty() { "not-allowed" } else { "pointer" },
                            if title.is_empty() || start_date_str.is_empty() || end_date_str.is_empty() { "#333" } else { "#2a6ef5" }
                        )}>
                        { if editing_id.is_some() { "Update Block" } else { "Save Block" } }
                    </button>
                </div>
            </div>
        </div>
    }
}
