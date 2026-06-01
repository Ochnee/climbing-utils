use yew::prelude::*;
use rand::seq::SliceRandom;
use rand::thread_rng;

#[function_component(ChaosWall)]
pub fn chaos_wall() -> Html {
    let limb = use_state(|| "".to_string());
    let color = use_state(|| "".to_string());

    let generate = {
        let limb = limb.clone();
        let color = color.clone();
        Callback::from(move |_| {
            let limbs = [
                "Right hand",
                "Left hand",
                "Right foot",
                "Left foot",
            ];
            let colors = [
                "#2780F5", //"blue",
                "green",
                "lime",
                "#F0D632", //"yellow",
                "orange",
                "#B32525", //"red",
                "#AC00ED", //purple",
                "black",
                "grey",
                "white",
            ];

            let mut rng = thread_rng();

            limb.set(limbs.choose(&mut rng).unwrap().to_string());
            color.set(colors.choose(&mut rng).unwrap().to_string());
        })
    };

    html! {
        <div class="chaos-wall">
            <h1>{ "Chaos Wall Generator" }</h1>
            <button class="generate-btn" onclick={generate}>{ "Generate" }</button>
            <div class="result">
                <span style={format!("color: {}", *color)}>{ (*limb).clone() }</span>
            </div>
        </div>
    }
}