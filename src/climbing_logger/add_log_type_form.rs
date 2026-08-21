use yew::prelude::*;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use crate::climbing_logger::models::LogType;
use crate::climbing_logger::db;

#[derive(Properties)]
pub struct AddLogTypeFormProps {
    pub db: Rc<idb::Database>,
    pub on_added: Callback<()>,
}

impl PartialEq for AddLogTypeFormProps {
    fn eq(&self, other: &Self) -> bool {
        self.on_added == other.on_added
    }
}

#[function_component(AddLogTypeForm)]
pub fn add_log_type_form(props: &AddLogTypeFormProps) -> Html {
    let name_input = use_state(|| String::new());
    let unit_input = use_state(|| String::new());

    let on_name_input = {
        let name_input = name_input.clone();
        Callback::from(move |e: InputEvent| {
            let input = e.target_unchecked_into::<HtmlInputElement>();
            name_input.set(input.value());
        })
    };

    let on_unit_input = {
        let unit_input = unit_input.clone();
        Callback::from(move |e: InputEvent| {
            let input = e.target_unchecked_into::<HtmlInputElement>();
            unit_input.set(input.value());
        })
    };

    let on_add = {
        let name_input = name_input.clone();
        let unit_input = unit_input.clone();
        let db = props.db.clone();
        let on_added = props.on_added.clone();
        Callback::from(move |_| {
            let name = (*name_input).clone();
            let unit = (*unit_input).clone();
            name_input.set(String::new());
            unit_input.set(String::new());
            let db = db.clone();
            let on_added = on_added.clone();
            spawn_local(async move {
                let lt = LogType { id: None, name, unit };
                let _ = db::add_log_type(&db, &lt).await;
                on_added.emit(());
            });
        })
    };

    html! {
        <>
        <style>{ include_str!("styling/log_types.css") }</style>
        <div class="left">
            <div>
                <input oninput={on_name_input} value={(*name_input).clone()} placeholder={"Name..."} />
                <input oninput={on_unit_input} value={(*unit_input).clone()} placeholder={"Unit..."} />
            </div>
            <div>
                <button onclick={on_add}>{ "Add" }</button>
            </div>
        </div>
        </>
    }
}
