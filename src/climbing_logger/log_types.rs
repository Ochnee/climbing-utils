use yew::prelude::*;

#[function_component(LogTypes)]
pub fn log_types() -> Html {
    html! {
        <div class="log_types">
            <div class="top_container">
                <h1>{ "Log Types" }</h1>
            </div>
            <div class="middle_container">
                <div class="left">
                    <div>
                        <input />
                    </div> 
                    <div>
                        <input />
                    </div> 
                </div> 
                <div class="right">
                    <div>
                        <button>{ "Add" }</button>
                    </div>
                    <div>
                        <button>{ "Search" }</button>
                    </div>
                </div> 
            </div>
            <div class="bottom_container">
                
            </div>
        </div>
    }
}