use yew::{
    Callback,
    Html,
    prelude::*, //
};
use yew_autoprops::autoprops;

use log::debug;

use web_sys::{
    HtmlInputElement,
    InputEvent, //
};

/// Controlled text input component.
#[autoprops]
#[component]
pub fn TextInput(
    #[prop_or_default] id: AttrValue,
    #[prop_or_default] name: AttrValue,
    value: AttrValue,
    on_change: Callback<AttrValue>,
) -> Html {
    let oninput = Callback::from(move |input_event: InputEvent| {
        on_change.emit(get_value_from_input_event(&input_event));
    });

    html! {
        <input
            type="text"
            id={id}
            name={name}
            value={value}
            oninput={oninput}
        />
    }
}

fn get_value_from_input_event(e: &InputEvent) -> AttrValue {
    let target = e.target_unchecked_into::<HtmlInputElement>().value();
    debug!("target: {target}");
    target.into()
}
