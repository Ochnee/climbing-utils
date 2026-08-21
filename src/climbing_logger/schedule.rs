use std::rc::Rc;
use std::collections::{HashSet, HashMap};
use yew::prelude::*;
use yew_router::prelude::*;
use wasm_bindgen_futures::spawn_local;
use js_sys::Date;
use wasm_bindgen::JsValue;
use crate::climbing_logger::db;
use crate::climbing_logger::models::*;
use crate::Route;

const DAY_SECS: i64 = 86400;

fn monday_of(ts: i64) -> i64 {
    let ts_midnight = ts - (ts % DAY_SECS);
    let date = Date::new(&JsValue::from_f64(ts_midnight as f64 * 1000.0));
    let day = date.get_day();
    let offset = if day == 0 { 6 } else { day - 1 };
    ts_midnight - (offset as i64 * DAY_SECS)
}

fn date_only(ts: i64) -> i64 {
    ts - (ts % DAY_SECS)
}

fn format_date_display(ts: i64) -> String {
    let d = Date::new(&JsValue::from_f64(ts as f64 * 1000.0));
    format!("{:02}/{:02}/{:04}", d.get_date(), d.get_month() + 1, d.get_full_year())
}

fn format_time(ts: i64) -> String {
    let d = Date::new(&JsValue::from_f64(ts as f64 * 1000.0));
    format!("{:02}:{:02}", d.get_hours(), d.get_minutes())
}

fn format_4week_label(start_mon: i64) -> String {
    let mon = Date::new(&JsValue::from_f64(start_mon as f64 * 1000.0));
    let last = Date::new(&JsValue::from_f64((start_mon + 27 * DAY_SECS) as f64 * 1000.0));
    format!(
        "{}/{:02} - {}/{:02}",
        mon.get_month() + 1,
        mon.get_date(),
        last.get_month() + 1,
        last.get_date(),
    )
}

fn luminance(hex: &str) -> f64 {
    let hex = hex.trim_start_matches('#');
    if hex.len() < 6 { return 0.0; }
    let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0) as f64;
    let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0) as f64;
    let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0) as f64;
    (r * 299.0 + g * 587.0 + b * 114.0) / 1000.0
}

fn text_color_for_bg(block_colors: &[String]) -> &str {
    if block_colors.is_empty() { return "#ccc"; }
    let sum: f64 = block_colors.iter().map(|c| luminance(c)).sum();
    let avg = sum / block_colors.len() as f64;
    if avg > 128.0 { "#111" } else { "#eee" }
}

fn day_cell_style(block_colors: &[String], is_selected: bool, is_today: bool) -> String {
    let selection = if is_selected { "box-shadow: inset 0 0 0 2px #fff;" } else { "" };
    let border = if is_selected { "border: 1px solid transparent;" } else if is_today { "border: 1px solid #2a6ef5;" } else { "border: 1px solid transparent;" };

    if block_colors.is_empty() {
        let base = if is_selected { "#1e3a5f" } else if is_today { "#2a2a2a" } else { "#1a1a1a" };
        return format!("background: {}; {} {}", base, border, selection);
    }

    if block_colors.len() == 1 {
        return format!("background: {}; {} {}", block_colors[0], border, selection);
    }

    let n = block_colors.len();
    let pct = 100.0 / n as f64;
    let mut stops = Vec::new();
    for (i, color) in block_colors.iter().enumerate() {
        let start = i as f64 * pct;
        let end = (i + 1) as f64 * pct;
        stops.push(format!("{} {}%", color, start));
        stops.push(format!("{} {}%", color, end));
    }
    format!("background: linear-gradient(to right, {}); {} {}", stops.join(", "), border, selection)
}

#[function_component(Schedule)]
pub fn schedule() -> Html {
    let db = use_state(|| None::<Rc<idb::Database>>);
    let blocks = use_state(|| Vec::<TrainingBlock>::new());
    let all_slots = use_state(|| Vec::<ScheduledSlot>::new());
    let completions = use_state(|| Vec::<ScheduledSessionLog>::new());
    let templates = use_state(|| Vec::<SessionLogType>::new());
    let log_types = use_state(|| Vec::<LogType>::new());
    let log_sessions_range = use_state(|| Vec::<LogSession>::new());
    let sessionless_logs_range = use_state(|| Vec::<Log>::new());
    let day_detail = use_state(|| None::<DayDetail>);
    let week_start = use_state(|| {
        let now = (js_sys::Date::now() / 1000.0) as i64;
        monday_of(now)
    });
    let selected_day = use_state(|| {
        let now = (js_sys::Date::now() / 1000.0) as i64;
        Some(date_only(now))
    });
    let expanded_planned = use_state(|| HashSet::<String>::new());
    let expanded_sessions = use_state(|| HashSet::<u32>::new());

    let load_range_data = {
        let db = db.clone();
        let log_sessions_range = log_sessions_range.clone();
        let sessionless_logs_range = sessionless_logs_range.clone();
        Callback::from(move |ws: i64| {
            let db = db.clone();
            let log_sessions_range = log_sessions_range.clone();
            let sessionless_logs_range = sessionless_logs_range.clone();
            spawn_local(async move {
                if let Some(ref database) = *db {
                    let range_start = ws;
                    let range_end = ws + 28 * DAY_SECS - 1;
                    if let Ok(ls) = db::get_log_sessions_in_range(database, range_start, range_end).await {
                        log_sessions_range.set(ls);
                    }
                    if let Ok(sl) = db::get_logs_without_session_in_range(database, range_start, range_end).await {
                        sessionless_logs_range.set(sl);
                    }
                }
            });
        })
    };

    let load_day = {
        let db = db.clone();
        let day_detail = day_detail.clone();
        let expanded_planned = expanded_planned.clone();
        let expanded_sessions = expanded_sessions.clone();
        Callback::from(move |day_ts: i64| {
            let db = db.clone();
            let day_detail = day_detail.clone();
            let expanded_planned = expanded_planned.clone();
            let expanded_sessions = expanded_sessions.clone();
            spawn_local(async move {
                if let Some(ref database) = *db {
                    if let Ok(detail) = db::load_day_detail(database, day_ts).await {
                        day_detail.set(Some(detail));
                        expanded_planned.set(HashSet::new());
                        expanded_sessions.set(HashSet::new());
                    }
                }
            });
        })
    };

    {
        let db = db.clone();
        let blocks = blocks.clone();
        let all_slots = all_slots.clone();
        let completions = completions.clone();
        let templates = templates.clone();
        let log_types = log_types.clone();
        let log_sessions_range = log_sessions_range.clone();
        let sessionless_logs_range = sessionless_logs_range.clone();
        let day_detail = day_detail.clone();
        let selected_day = selected_day.clone();
        let expanded_planned = expanded_planned.clone();
        let expanded_sessions = expanded_sessions.clone();
        use_effect_with((), move |_| {
            let db = db.clone();
            let blocks = blocks.clone();
            let all_slots = all_slots.clone();
            let completions = completions.clone();
            let templates = templates.clone();
            let log_types = log_types.clone();
            let log_sessions_range = log_sessions_range.clone();
            let sessionless_logs_range = sessionless_logs_range.clone();
            let day_detail = day_detail.clone();
            let selected_day = selected_day.clone();
            let expanded_planned = expanded_planned.clone();
            let expanded_sessions = expanded_sessions.clone();
            spawn_local(async move {
                if let Ok(database) = db::init().await {
                    let rc = Rc::new(database);
                    if let Ok(b) = db::get_all_training_blocks(&rc).await { blocks.set(b); }
                    if let Ok(s) = db::get_all_scheduled_slots(&rc).await { all_slots.set(s); }
                    if let Ok(c) = db::get_all_scheduled_session_logs(&rc).await { completions.set(c); }
                    if let Ok(t) = db::get_all_session_log_types(&rc).await { templates.set(t); }
                    if let Ok(lt) = db::get_all_log_types(&rc).await { log_types.set(lt); }

                    let ws = monday_of((js_sys::Date::now() / 1000.0) as i64);
                    let range_start = ws;
                    let range_end = ws + 28 * DAY_SECS - 1;
                    if let Ok(ls) = db::get_log_sessions_in_range(&rc, range_start, range_end).await {
                        log_sessions_range.set(ls);
                    }
                    if let Ok(sl) = db::get_logs_without_session_in_range(&rc, range_start, range_end).await {
                        sessionless_logs_range.set(sl);
                    }

                    let sd = date_only((js_sys::Date::now() / 1000.0) as i64);
                    if let Ok(detail) = db::load_day_detail(&rc, sd).await {
                        day_detail.set(Some(detail));
                        expanded_planned.set(HashSet::new());
                        expanded_sessions.set(HashSet::new());
                    }

                    db.set(Some(rc));
                }
            });
        });
    }

    let template_map: HashMap<u32, String> = templates.iter()
        .filter_map(|t| t.id.map(|id| (id, t.title.clone())))
        .collect();

    let block_map: HashMap<u32, &TrainingBlock> = blocks.iter()
        .filter_map(|b| b.id.map(|id| (id, b)))
        .collect();

    let completion_key: HashMap<(u32, i64), u32> = completions.iter()
        .filter_map(|c| Some((c.slot_id, c.date, c.log_session_id)))
        .map(|(sid, date, lid)| ((sid, date), lid))
        .collect();

    let completed_log_session_ids: HashSet<u32> = completions.iter()
        .map(|c| c.log_session_id)
        .collect();

    let log_date_set: HashSet<i64> = {
        let mut s: HashSet<i64> = HashSet::new();
        for ls in log_sessions_range.iter() {
            s.insert(date_only(ls.date));
        }
        for log in sessionless_logs_range.iter() {
            s.insert(date_only(log.timestamp));
        }
        s
    };

    let now_ts = (js_sys::Date::now() / 1000.0) as i64;
    let today_ts = date_only(now_ts);

    let go_prev = {
        let week_start = week_start.clone();
        let load_range_data = load_range_data.clone();
        let load_day = load_day.clone();
        let selected_day = selected_day.clone();
        Callback::from(move |_| {
            let new_ws = *week_start - 28 * DAY_SECS;
            week_start.set(new_ws);
            load_range_data.emit(new_ws);
            if let Some(sd) = *selected_day {
                load_day.emit(sd);
            }
        })
    };

    let go_next = {
        let week_start = week_start.clone();
        let load_range_data = load_range_data.clone();
        let load_day = load_day.clone();
        let selected_day = selected_day.clone();
        Callback::from(move |_| {
            let new_ws = *week_start + 28 * DAY_SECS;
            week_start.set(new_ws);
            load_range_data.emit(new_ws);
            if let Some(sd) = *selected_day {
                load_day.emit(sd);
            }
        })
    };

    let go_today = {
        let week_start = week_start.clone();
        let load_range_data = load_range_data.clone();
        let load_day = load_day.clone();
        let selected_day = selected_day.clone();
        Callback::from(move |_| {
            let now = (js_sys::Date::now() / 1000.0) as i64;
            let new_ws = monday_of(now);
            week_start.set(new_ws);
            load_range_data.emit(new_ws);
            let td = date_only(now);
            selected_day.set(Some(td));
            load_day.emit(td);
        })
    };

    let day_names = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

    let week_days: Vec<(i64, String)> = (0..28).map(|i| {
        let day_ts = *week_start + i * DAY_SECS;
        let date = Date::new(&JsValue::from_f64(day_ts as f64 * 1000.0));
        let label = format!("{}", date.get_date());
        (day_ts, label)
    }).collect();

    let cached_block_colors: HashMap<i64, Vec<String>> = {
        let mut m = HashMap::new();
        for (day_ts, _) in &week_days {
            let mut colors: Vec<String> = Vec::new();
            for block in blocks.iter() {
                if block.id.is_some() && *day_ts >= block.start_date && *day_ts <= block.end_date {
                    colors.push(block.color.clone());
                }
            }
            m.insert(*day_ts, colors);
        }
        m
    };

    let cached_planned: HashMap<i64, Vec<PlannedSession>> = {
        let mut m = HashMap::new();
        for (day_ts, _) in &week_days {
            let date = Date::new(&JsValue::from_f64(*day_ts as f64 * 1000.0));
            let dow = { let d = date.get_day(); if d == 0 { 6 } else { d - 1 } } as u8;
            let mut planned = Vec::new();
            for block in blocks.iter() {
                let bid = match block.id {
                    Some(id) => id,
                    None => continue,
                };
                if *day_ts < block.start_date || *day_ts > block.end_date {
                    continue;
                }
                let wc = block.week_count.max(1) as u8;
                let days_since_start = *day_ts - block.start_date;
                let week_index = if days_since_start >= 0 {
                    (days_since_start / (7 * DAY_SECS)) as u8 % wc
                } else { 0 };
                let block_slots: Vec<&ScheduledSlot> = all_slots.iter()
                    .filter(|s| s.block_id == bid && s.day_of_week == dow && s.week_index == week_index)
                    .collect();
                for slot in block_slots {
                    let completed = completion_key.contains_key(&(slot.id.unwrap_or(0), *day_ts));
                    let log_session_id = completion_key.get(&(slot.id.unwrap_or(0), *day_ts)).copied();
                    let template_title = template_map.get(&slot.session_log_type_id)
                        .cloned()
                        .unwrap_or_else(|| "Unknown".to_string());
                    let block_title = block_map.get(&bid)
                        .map(|b| b.title.clone())
                        .unwrap_or_else(|| "Unknown".to_string());
                    let block_color = block_map.get(&bid)
                        .map(|b| b.color.clone())
                        .unwrap_or_else(|| "#888".to_string());
                    planned.push(PlannedSession {
                        slot: slot.clone(),
                        date: *day_ts,
                        block_title,
                        block_color,
                        template_title,
                        completed,
                        log_session_id,
                    });
                }
            }
            planned.sort_by(|a, b| {
                let a_dow = a.slot.day_of_week;
                let b_dow = b.slot.day_of_week;
                a_dow.cmp(&b_dow)
            });
            m.insert(*day_ts, planned);
        }
        m
    };

    let on_day_click = {
        let selected_day = selected_day.clone();
        let load_day = load_day.clone();
        Callback::from(move |ts: i64| {
            selected_day.set(Some(ts));
            load_day.emit(ts);
        })
    };

    let navigator = use_navigator().unwrap();
    let on_log = {
        let navigator = navigator.clone();
        Callback::from(move |(slot_id, template_id, date_ts): (u32, u32, i64)| {
            let route = Route::AddLogSession;
            let query: Vec<(&str, String)> = vec![
                ("template_id", template_id.to_string()),
                ("date", date_ts.to_string()),
                ("slot_id", slot_id.to_string()),
            ];
            navigator.push_with_query(&route, &query).unwrap();
        })
    };

    let toggle_planned = {
        let expanded_planned = expanded_planned.clone();
        Callback::from(move |key: String| {
            let mut set = (*expanded_planned).clone();
            if set.contains(&key) {
                set.remove(&key);
            } else {
                set.insert(key);
            }
            expanded_planned.set(set);
        })
    };

    let toggle_session = {
        let expanded_sessions = expanded_sessions.clone();
        Callback::from(move |session_id: u32| {
            let mut set = (*expanded_sessions).clone();
            if set.contains(&session_id) {
                set.remove(&session_id);
            } else {
                set.insert(session_id);
            }
            expanded_sessions.set(set);
        })
    };

    let sd = *selected_day;
    let selected_detail = (*day_detail).clone();
    let selected_planned = sd.and_then(|d| cached_planned.get(&d).cloned());

    html! {
        <div style="display: flex; flex-direction: column; gap: 16px; max-width: 600px;">
            <style>{"
                @media (max-width: 500px) {
                    .cal-cell { padding: 6px 2px !important; }
                    .cal-num { font-size: 0.85rem !important; }
                    .cal-header { font-size: 0.75rem !important; padding: 2px !important; }
                }
            "}</style>
            <h1 style="font-size: 1.5rem; color: #fff;">{ "Schedule" }</h1>

            <div style="display: flex; align-items: center; justify-content: space-between; gap: 8px;">
                <button onclick={go_prev} style="font-size: 0.85rem;">{ "< Prev" }</button>
                <span style="color: #ccc; font-weight: 500;">{ format_4week_label(*week_start) }</span>
                <button onclick={go_next} style="font-size: 0.85rem;">{ "Next >" }</button>
                <button onclick={go_today} style="font-size: 0.85rem;">{ "Today" }</button>
            </div>

            <div style="display: grid; grid-template-columns: repeat(7, 1fr); gap: 4px;">
                { for day_names.iter().map(|name| {
                    html! { <div class="cal-header" style="text-align: center; color: #888; font-size: 0.85rem; padding: 4px;">{ name }</div> }
                })}
                { for week_days.iter().map(|(ts, label)| {
                    let block_colors = cached_block_colors.get(ts).cloned().unwrap_or_default();
                    let is_today = today_ts == *ts;
                    let is_selected = sd == Some(*ts);
                    let has_logs = log_date_set.contains(ts);
                    let style = day_cell_style(&block_colors, is_selected, is_today);
                    let onclick = {
                        let on_click = on_day_click.clone();
                        let ts = *ts;
                        Callback::from(move |_| on_click.emit(ts))
                    };
                    html! {
                        <div class="cal-cell" onclick={onclick} style={format!(
                            "width: 100%; height: 100%; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; padding: 10px 0; border-radius: 8px; cursor: pointer; {}",
                            style
                        )}>
                            <span class="cal-num" style={format!("color: {}; font-size: 1rem;", if is_today && block_colors.is_empty() { "#fff" } else { text_color_for_bg(&block_colors) })}>{ label }</span>
                            if has_logs {
                                <div style="width: 8px; height: 8px; border-radius: 50%; background: #4caf50;" />
                            }
                        </div>
                    }
                })}
            </div>

            if let (Some(day_ts), Some(ref detail)) = (sd, selected_detail.as_ref()) {
                {{ let planned = selected_planned.as_ref().map(|v| v.as_slice()).unwrap_or(&[]);
                let has_planned = !planned.is_empty();
                html! { <div style="display: flex; flex-direction: column; gap: 8px;">
                    <h3 style="color: #ccc; font-size: 1rem; margin: 0;">{ format!("Schedule for {}", format_date_display(day_ts)) }</h3>

                    if has_planned {
                        <span style="color: #aaa; font-size: 0.85rem;">{ "Planned" }</span>
                        { for planned.iter().map(|p| {
                            let key = format!("{}-{}", p.slot.id.unwrap_or(0), p.date);
                            let is_expanded = expanded_planned.contains(&key);
                            let on_toggle = {
                                let toggle_planned = toggle_planned.clone();
                                let key = key.clone();
                                Callback::from(move |_| toggle_planned.emit(key.clone()))
                            };
                            let on_log_click = {
                                let on_log = on_log.clone();
                                let slot_id = p.slot.id.unwrap_or(0);
                                let template_id = p.slot.session_log_type_id;
                                let date_ts = p.date;
                                Callback::from(move |_| on_log.emit((slot_id, template_id, date_ts)))
                            };
                            html! {
                                <div style="display: flex; flex-direction: column; gap: 4px;">
                                    <div
                                        onclick={on_toggle}
                                        style="display: flex; align-items: center; gap: 8px; padding: 10px 12px; background: #1a1a1a; border-radius: 8px; cursor: pointer;"
                                    >
                                        <span style="color: #888; font-size: 0.85rem;">{ if is_expanded { "▼" } else { "▶" } }</span>
                                        if p.completed {
                                            <span style="color: #4caf50;">{ "✓" }</span>
                                        }
                                        <span style={format!("display: inline-block; width: 10px; height: 10px; border-radius: 50%; background: {}; flex-shrink: 0;", p.block_color)} />
                                        <span style={format!("color: {};", if p.completed { "#888" } else { "#eee" })}>
                                            { &p.template_title }
                                        </span>
                                        <span style="color: #888; font-size: 0.85rem; margin-left: 8px;">{ &p.block_title }</span>
                                    </div>
                                    if is_expanded {
                                        <div style="display: flex; flex-direction: column; gap: 4px; padding-left: 28px;">
                                            if !p.completed {
                                                <button onclick={on_log_click} style="padding: 8px 16px; font-size: 0.85rem; width: fit-content;">
                                                    { "Log Session" }
                                                </button>
                                                if !p.slot.notes.is_empty() {
                                                    <div style="color: #888; font-size: 0.85rem; padding: 4px 0;">
                                                        { &p.slot.notes }
                                                    </div>
                                                }
                                            } else {
                                                <div style="color: #4caf50; font-size: 0.9rem; padding: 4px 0;">
                                                    { "Completed" }
                                                </div>
                                                if !p.slot.notes.is_empty() {
                                                    <div style="color: #888; font-size: 0.85rem; padding: 4px 0;">
                                                        { &p.slot.notes }
                                                    </div>
                                                }
                                            }
                                        </div>
                                    }
                                </div>
                            }
                        })}
                    }

                    if !detail.sessions.is_empty() {
                        <span style="color: #aaa; font-size: 0.85rem;">{ "Sessions" }</span>
                        { for detail.sessions.iter().map(|s| {
                            let sid = s.session.id.unwrap_or(0);
                            let is_completed_planned = completed_log_session_ids.contains(&sid);
                            if is_completed_planned {
                                return Html::default();
                            }
                            let is_expanded = expanded_sessions.contains(&sid);
                            let on_toggle = {
                                let toggle_session = toggle_session.clone();
                                Callback::from(move |_| toggle_session.emit(sid))
                            };
                            html! {
                                <div style="display: flex; flex-direction: column; gap: 4px;">
                                    <div
                                        onclick={on_toggle}
                                        style="display: flex; align-items: center; gap: 8px; padding: 10px 12px; background: #1a1a1a; border-radius: 8px; cursor: pointer;"
                                    >
                                        <span style="color: #888; font-size: 0.85rem;">{ if is_expanded { "▼" } else { "▶" } }</span>
                                        <span style="color: #eee;">{ &s.template_title }</span>
                                        <span style="color: #888; font-size: 0.85rem; margin-left: auto;">{ format_time(s.session.date) }</span>
                                    </div>
                                    if is_expanded {
                                        <div style="display: flex; flex-direction: column; gap: 2px; padding-left: 28px;">
                                            { for s.logs.iter().map(|log| {
                                                html! {
                                                    <div style="display: flex; align-items: center; gap: 8px; padding: 6px 10px; background: #232323; border-radius: 6px;">
                                                        <span style="color: #ccc; font-size: 0.9rem;">
                                                            { format!("{} ({})", log.field_title, log.log_type_name) }
                                                        </span>
                                                        <span style="margin-left: auto; color: #fff; font-weight: 500;">
                                                            { format!("{} {}", log.value, log.log_type_unit) }
                                                        </span>
                                                    </div>
                                                }
                                            })}
                                        </div>
                                    }
                                </div>
                            }
                        })}
                    }

                    if !detail.sessionless_logs.is_empty() {
                        <span style="color: #aaa; font-size: 0.85rem; margin-top: 8px;">{ "Sessionless Logs" }</span>
                        { for detail.sessionless_logs.iter().map(|log| {
                            html! {
                                <div style="display: flex; align-items: center; gap: 8px; padding: 8px 12px; background: #1a1a1a; border-radius: 8px;">
                                    <span style="color: #ccc; font-size: 0.9rem;">
                                        { format!("{} ({})", log.field_title, log.log_type_name) }
                                    </span>
                                    <span style="color: #888; font-size: 0.85rem; margin-left: 8px;">{ format_time(log.timestamp) }</span>
                                    <span style="margin-left: auto; color: #fff; font-weight: 500;">
                                        { format!("{} {}", log.value, log.log_type_unit) }
                                    </span>
                                </div>
                            }
                        })}
                    }

                    if !has_planned && detail.sessions.is_empty() && detail.sessionless_logs.is_empty() {
                        <p style="color: #666; font-size: 0.9rem;">{ "Nothing for this day." }</p>
                    }
                </div> }}
            }
        }
        </div>
    }
}
