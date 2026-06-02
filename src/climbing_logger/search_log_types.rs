use yew::prelude::*;
use web_sys::HtmlInputElement;

#[derive(Properties, PartialEq)]
pub struct SearchLogTypesProps {
    pub on_search: Callback<String>,
}

#[function_component(SearchLogTypes)]
pub fn search_log_types(props: &SearchLogTypesProps) -> Html {
    let value = use_state(|| String::new());

    let on_input = {
        let value = value.clone();
        let on_search = props.on_search.clone();
        Callback::from(move |e: InputEvent| {
            let input = e.target_unchecked_into::<HtmlInputElement>();
            let val = input.value();
            value.set(val.clone());
            on_search.emit(val);
        })
    };

    html! {
        <input
            class="search-input"
            oninput={on_input}
            value={(*value).clone()}
            placeholder={ "Search..." }
        />
    }
}
