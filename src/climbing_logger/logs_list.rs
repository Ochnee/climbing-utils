use std::rc::Rc;
use std::collections::HashMap;
use yew::prelude::*;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use js_sys::Date;
use wasm_bindgen::JsValue;
use crate::climbing_logger::db;
use crate::climbing_logger::models::*;

fn format_timestamp(ts: i64) -> String {
    let date = Date::new(&JsValue::from_f64(ts as f64 * 1000.0));
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}",
        date.get_full_year(),
        date.get_month() + 1,
        date.get_date(),
        date.get_hours(),
        date.get_minutes()
    )
}

fn render_list_view(
    logs: &[Log],
    type_map: &HashMap<u32, &LogType>,
    session_map: &HashMap<u32, &LogSession>,
) -> Html {
    html! {
        <div style="display: flex; flex-direction: column; gap: 4px;">
            { for logs.iter().map(|log| {
                let lt_info = type_map.get(&log.log_type_id);
                let lt_name = lt_info.map(|lt| lt.name.as_str()).unwrap_or("Unknown");
                let unit = lt_info.map(|lt| lt.unit.as_str()).unwrap_or("");
                let has_session = log.log_session_id.is_some();
                let session_exists = log.log_session_id
                    .and_then(|sid| session_map.get(&sid))
                    .is_some();
                let warn = has_session && !session_exists;

                html! {
                    <div style="display: flex; align-items: center; gap: 12px; padding: 10px 12px; background: #1a1a1a; border-radius: 8px; font-size: 0.95rem;">
                        if warn {
                            <span style="color: #ffa500; cursor: help; font-size: 1rem;" title="Linked session not found">
                                { "⚠" }
                            </span>
                        }
                        <span style="color: #fff; font-weight: 500; min-width: 100px;">{ lt_name }</span>
                        <span style="color: #2a6ef5; font-weight: bold;">{ log.value }</span>
                        <span style="color: #888; font-size: 0.85rem;">{ unit }</span>
                        <span style="color: #666; font-size: 0.85rem; margin-left: auto;">
                            { format_timestamp(log.timestamp) }
                        </span>
                    </div>
                }
            })}
        </div>
    }
}

fn render_chart_view(
    logs: &[Log],
    type_map: &HashMap<u32, &LogType>,
    has_selection: bool,
) -> Html {
    if !has_selection {
        return html! { <p style="color: #888;">{ "Select a type above" }</p> };
    }
    if logs.is_empty() {
        return html! { <p style="color: #888;">{ "No data for this type" }</p> };
    }

    html! {
        <div style="background: #1a1a1a; border-radius: 12px; padding: 20px;">
            { render_line_chart(logs, type_map) }
        </div>
    }
}

#[function_component(LogsList)]
pub fn logs_list() -> Html {
    let db = use_state(|| None::<Rc<idb::Database>>);
    let logs = use_state(|| Vec::<Log>::new());
    let log_types = use_state(|| Vec::<LogType>::new());
    let log_sessions = use_state(|| Vec::<LogSession>::new());
    let show_chart = use_state(|| false);
    let selected_type = use_state(|| None::<u32>);

    {
        let db = db.clone();
        let logs = logs.clone();
        let log_types = log_types.clone();
        let log_sessions = log_sessions.clone();
        use_effect_with((), move |_| {
            spawn_local(async move {
                if let Ok(database) = db::init().await {
                    if let Ok(lt) = db::get_all_log_types(&database).await { log_types.set(lt); }
                    if let Ok(ls) = db::get_all_log_sessions(&database).await { log_sessions.set(ls); }
                    if let Ok(l) = db::get_all_logs(&database).await { logs.set(l); }
                    db.set(Some(Rc::new(database)));
                }
            });
        });
    }

    {
        let db = db.clone();
        let logs = logs.clone();
        let selected_type = selected_type.clone();
        use_effect_with(*selected_type, move |st| {
            let st = *st;
            let db = db.clone();
            let logs = logs.clone();
            spawn_local(async move {
                let database = match db.as_ref() {
                    Some(d) => d,
                    None => return,
                };
                let result = match st {
                    Some(type_id) => db::get_logs_by_type(database, type_id).await,
                    None => db::get_all_logs(database).await,
                };
                if let Ok(l) = result { logs.set(l); }
            });
        });
    }

    let type_map: HashMap<u32, &LogType> = log_types.iter()
        .filter_map(|lt| lt.id.map(|id| (id, lt)))
        .collect();
    let session_map: HashMap<u32, &LogSession> = log_sessions.iter()
        .filter_map(|ls| ls.id.map(|id| (id, ls)))
        .collect();

    let type_options: Html = log_types.iter().map(|lt| {
        let is_selected = *selected_type == lt.id;
        html! { <option value={lt.id.unwrap_or(0).to_string()} selected={is_selected}>{ &lt.name }</option> }
    }).collect();

    let toggle_view = {
        let show_chart = show_chart.clone();
        Callback::from(move |_| show_chart.set(!*show_chart))
    };

    let on_type_select = {
        let selected_type = selected_type.clone();
        Callback::from(move |e: Event| {
            let input = e.target_unchecked_into::<HtmlInputElement>();
            let val = input.value();
            selected_type.set(if val.is_empty() { None } else { Some(val.parse().unwrap()) });
        })
    };

    html! {
        <div style="display: flex; flex-direction: column; gap: 16px;">
            <div style="display: flex; align-items: center; justify-content: space-between;">
                <h1 style="font-size: 1.5rem; color: #fff;">{ "Logs" }</h1>
                <button onclick={toggle_view}>
                    { if *show_chart { "List View" } else { "Chart View" } }
                </button>
            </div>

            <select onchange={on_type_select} style="width: 300px;">
                <option value="">{ "All types..." }</option>
                { type_options }
            </select>

            if *show_chart {
                { render_chart_view(&logs, &type_map, selected_type.is_some()) }
            } else {
                { render_list_view(&logs, &type_map, &session_map) }
            }
        </div>
    }
}

fn render_line_chart(logs: &[Log], type_map: &HashMap<u32, &LogType>) -> Html {
    let mut data: Vec<(i64, f64)> = logs.iter().map(|l| (l.timestamp, l.value)).collect();
    data.sort_by(|a, b| a.0.cmp(&b.0));

    let width: f64 = 600.0;
    let height: f64 = 300.0;
    let pad: f64 = 50.0;
    let chart_w = width - 2.0 * pad;
    let chart_h = height - 2.0 * pad;

    let min_x = data.first().map(|d| d.0).unwrap_or(0);
    let max_x = data.last().map(|d| d.0).unwrap_or(1);
    let min_y = data.iter().map(|d| d.1).fold(f64::INFINITY, f64::min);
    let max_y = data.iter().map(|d| d.1).fold(f64::NEG_INFINITY, f64::max);

    let x_range = if max_x == min_x { 1.0 } else { (max_x - min_x) as f64 };
    let y_pad_adj = (max_y - min_y) * 0.1;
    let y_min = min_y - y_pad_adj;
    let y_max = max_y + y_pad_adj;
    let y_range = if (y_max - y_min).abs() < f64::EPSILON { 1.0 } else { y_max - y_min };

    let point_strs: Vec<String> = data.iter()
        .map(|(x, y)| {
            let px = pad + ((*x as f64 - min_x as f64) / x_range) * chart_w;
            let py = pad + chart_h - ((y - y_min) / y_range) * chart_h;
            format!("{},{}", px, py)
        })
        .collect();
    let points = point_strs.join(" ");

    let lt_name = logs.first()
        .and_then(|l| type_map.get(&l.log_type_id))
        .map(|lt| format!("{} ({})", lt.name, lt.unit))
        .unwrap_or_default();

    let mid_idx = data.len() / 2;
    let x_labels = [
        (0, data[0].0),
        (mid_idx, data[mid_idx].0),
        (data.len() - 1, data[data.len() - 1].0),
    ];

    let y_ticks = 5;
    let y_tick_step = y_range / y_ticks as f64;

    let axis_bottom = height - pad;

    html! {
        <svg width="100%" height={height.to_string()} viewBox={format!("0 0 {} {}", width, height)} style="font-family: sans-serif;">
            <text x={(width / 2.0).to_string()} y="20" text-anchor="middle" fill="#ccc" font-size="14">{ lt_name }</text>
            <line x1={pad.to_string()} y1={pad.to_string()} x2={pad.to_string()} y2={axis_bottom.to_string()} stroke="#444" stroke-width="1" />
            <line x1={pad.to_string()} y1={axis_bottom.to_string()} x2={(width - pad).to_string()} y2={axis_bottom.to_string()} stroke="#444" stroke-width="1" />
            <polyline points={points} fill="none" stroke="#2a6ef5" stroke-width="2" />
            { for x_labels.iter().map(|&(_, ts)| {
                let px = pad + ((ts as f64 - min_x as f64) / x_range) * chart_w;
                let label = if data.len() > 1 {
                    let d = Date::new(&JsValue::from_f64(ts as f64 * 1000.0));
                    format!("{:02}/{:02}", d.get_month() + 1, d.get_date())
                } else { String::new() };
                html! {
                    <>
                        <line x1={px.to_string()} y1={axis_bottom.to_string()} x2={px.to_string()} y2={(axis_bottom + 5.0).to_string()} stroke="#444" stroke-width="1" />
                        <text x={px.to_string()} y={(axis_bottom + 18.0).to_string()} text-anchor="middle" fill="#888" font-size="11">{ label }</text>
                    </>
                }
            })}
            { for (0..=y_ticks).map(|i| {
                let y_val = y_min + y_tick_step * i as f64;
                let py = pad + chart_h - ((y_val - y_min) / y_range) * chart_h;
                let label = if y_val.fract().abs() < f64::EPSILON { format!("{}", y_val as i64) } else { format!("{:.1}", y_val) };
                html! {
                    <>
                        <line x1={(pad - 5.0).to_string()} y1={py.to_string()} x2={pad.to_string()} y2={py.to_string()} stroke="#444" stroke-width="1" />
                        <text x={(pad - 8.0).to_string()} y={py.to_string()} text-anchor="end" dominant-baseline="middle" fill="#888" font-size="11">{ label }</text>
                    </>
                }
            })}
        </svg>
    }
}
