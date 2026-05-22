use yew::prelude::*;
use rand::seq::SliceRandom;
use rand::thread_rng;

#[function_component(App)]
fn app() -> Html {
    let output = use_state(|| "Press generate".to_string());

    let generate = {
        let output = output.clone();
        Callback::from(move |_| {
            let holds = ["jug", "crimp", "sloper", "pinch"];
            let moves = ["dyno", "cross", "drop knee", "heel hook"];

            let mut rng = thread_rng();

            let hold = holds.choose(&mut rng).unwrap();
            let mv = moves.choose(&mut rng).unwrap();

            output.set(format!(
                "Use only {hold} holds and finish with a {mv}"
            ));
        })
    };

    html! {
        <div style="font-family: sans-serif; padding: 20px;">
            <h1>{ "Chaos Wall Generator" }</h1>
            <button onclick={generate}>{ "Generate" }</button>
            <p>{ (*output).clone() }</p>
        </div>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}