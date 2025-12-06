use gloo_timers::callback::Interval;
//use js_sys::Date;
use wasm_bindgen::JsCast;
use web_sys::{window, HtmlAudioElement};
use yew::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Preseason,   // > 30 days
    Cranberry,   // 14..=30
    Nervous,     // 7..=13
    HideAndSeek, // 3..=6
    Panic,       // 1..=2
    Today,       // 0
    Leftovers,   // < 0
}

#[derive(Clone)]
struct Countdown {
    days: i64,
    hours: i64,
    mins: i64,
    secs: i64,
    phase: Phase,
}

fn ms_until_target() -> f64 {
    // JS Date months are 0-based: 10 = November
    let target = js_sys::Date::new_with_year_month_day_hr_min_sec(2025, 10, 27, 0, 0, 0);
    target.get_time() - js_sys::Date::new_0().get_time()
}


fn compute_countdown() -> Countdown {
    let ms = ms_until_target();
    let total_secs = (ms / 1000.0).floor() as i64;
    let sign = if total_secs >= 0 { 1 } else { -1 };
    let abs = total_secs.abs();

    let days = (abs / 86_400) * sign;
    let hours = ((abs % 86_400) / 3_600) * sign;
    let mins = ((abs % 3_600) / 60) * sign;
    let secs = (abs % 60) * sign;

    let phase = if days > 30 {
        Phase::Preseason
    } else if (14..=30).contains(&days) {
        Phase::Cranberry
    } else if (7..=13).contains(&days) {
        Phase::Nervous
    } else if (3..=6).contains(&days) {
        Phase::HideAndSeek
    } else if (1..=2).contains(&days) {
        Phase::Panic
    } else if days == 0 {
        Phase::Today
    } else {
        Phase::Leftovers
    };

    Countdown { days, hours, mins, secs, phase }
}

#[function_component(App)]
fn app() -> Html {
    let countdown = use_state(compute_countdown);
    {
        let countdown = countdown.clone();
        use_effect(move || {
            let handle = Interval::new(1000, move || countdown.set(compute_countdown()));
            || drop(handle)
        });
    }

    let play_audio = Callback::from(move |_| {
        if let Some(win) = window() {
            if let Some(doc) = win.document() {
                if let Some(el) = doc.get_element_by_id("gobble-audio") {
                    if let Ok(audio) = el.dyn_into::<HtmlAudioElement>() {
                        let _ = audio.play();
                    }
                }
            }
        }
    });

    let (stage_text, wobble_class, show_leaves, show_sign, show_confetti) = match countdown.phase {
        Phase::Preseason   => ("🍂 Preseason Mode — leaf-watching season.", "",            true,  false, false),
        Phase::Cranberry   => ("🫙 Cranberry Countdown — recipes unlocked.", "wobble-slow", true,  false, false),
        Phase::Nervous     => ("😅 The turkey is getting nervous…",          "wobble-slow", true,  true,  false),
        Phase::HideAndSeek => ("🫣 Hide & Seek Mode — is that a farmer?",    "wobble-fast", false, true,  false),
        Phase::Panic       => ("🚨 Panic Mode — 'Eat More Chicken!'",        "wobble-fast", false, true,  false),
        Phase::Today       => ("🦃 It's TODAY! Happy Thanksgiving!",         "wobble-fast", false, false, true),
        Phase::Leftovers   => ("🥧 Leftovers Mode — turkey naps & pies.",     "",            false, false, false),
    };

    let (d, h, m, s) = (countdown.days, countdown.hours.abs(), countdown.mins.abs(), countdown.secs.abs());

    html! {
      <div class="card">
        <div class="header">
          <div class="title">{ "🦃 Happy Thanksgiving 2025" }</div>
          <div class="countdown">
            {
              if d >= 0 {
                html!{ format!("{}d {:02}h {:02}m {:02}s", d, h, m, s) }
              } else {
                html!{ format!("+{}d since Thanksgiving", d.abs()) }
              }
            }
          </div>
        </div>

        <div class="stage">{ stage_text }</div>

        <div class="scene">
          { if show_leaves { leaves_layer(18) } else { html!{} } }

          <div class={classes!(wobble_class)} style="width:70%; max-width:800px">
            { turkey_svg() }
          </div>

          { if show_sign { html!{ <div class="sign">{ "Eat More Chicken! :-)" }</div> } } else { html!{} } }

          { if show_confetti { confetti_layer(80) } else { html!{} } }
        </div>

        <div class="footer">
          <button class="btn" onclick={play_audio}>{ "🔊 Gobble" }</button>
          <audio id="gobble-audio" src="./assets/gobble.mp3" preload="auto"></audio>
          <a class="btn" href="./assets/cartoon-turkey-with-sign2.png" target="_blank">{ "🖼️ View Sign PNG" }</a>
        </div>
      </div>
    }
}

fn leaves_layer(n: usize) -> Html {
    let elems = (0..n).map(|i| {
        let left = (i * 997 % 100) as i32;
        let dur  = 6 + (i % 5) as i32;       // 6..10s
        let delay= (i * 173 % 500) as i32;   // ms
        let style = format!("left:{}%; animation-duration:{}s; animation-delay:{}ms;", left, dur, delay);
        html! { <span class="leaf" style={style}></span> }
    });
    html! { <>{ for elems }</> }
}

fn confetti_layer(n: usize) -> Html {
    let pieces = (0..n).map(|i| {
        let left = (i * 131 % 100) as i32;
        let color = ["#ff6b6b","#ffd93d","#6bcBff","#b28dff","#4cd97b"][i % 5];
        let delay = (i * 47 % 700) as i32;
        let dur = 1800 + (i * 37 % 1200) as i32;
        let style = format!("left:{}%; background:{}; animation-delay:{}ms; animation-duration:{}ms;", left, color, delay, dur);
        html! { <i style={style}></i> }
    });
    html! { <div class="confetti">{ for pieces }</div> }
}

fn turkey_svg() -> Html {
    html! {
      <svg viewBox="0 0 800 600" width="100%" height="auto" role="img" aria-label="Turkey">
        <g aria-label="feathers-brown">
          { for (0..7).map(|i| feather_ellipse(400.0, 300.0, 210.0, 110.0, i as f32 * 15.0 - 45.0, "#8b4513")) }
        </g>
        <g aria-label="feathers-orange">
          { for (0..5).map(|i| feather_ellipse(400.0, 310.0, 160.0,  90.0, i as f32 * 15.0 - 30.0, "#ff8c00")) }
        </g>

        <circle cx="400" cy="360" r="90" fill="#ffd54a" stroke="#000" stroke-width="4" />
        <circle cx="400" cy="250" r="50" fill="#ffd54a" stroke="#000" stroke-width="4" />

        <circle cx="385" cy="235" r="7" fill="#000"/>
        <circle cx="415" cy="235" r="7" fill="#000"/>
        <circle cx="400" cy="250" r="7" fill="#000"/>

        <g stroke="#000" stroke-width="6" stroke-linecap="round">
          <line x1="410" y1="450" x2="410" y2="500" />
          <line x1="410" y1="500" x2="420" y2="510" />
          <line x1="410" y1="500" x2="400" y2="510" />
          <line x1="410" y1="500" x2="410" y2="515" />
          <line x1="390" y1="450" x2="390" y2="500" />
          <line x1="390" y1="500" x2="380" y2="510" />
          <line x1="390" y1="500" x2="400" y2="510" />
          <line x1="390" y1="500" x2="390" y2="515" />
        </g>

        <g transform="translate(400,190)">
          <line x1="-70" y1="0" x2="70" y2="0" stroke="#000" stroke-width="6"/>
          <rect x="-40" y="-40" width="80" height="40" fill="#000" stroke="#000" stroke-width="2" />
        </g>
      </svg>
    }
}

fn feather_ellipse(cx: f32, cy: f32, rx: f32, ry: f32, deg: f32, color: &str) -> Html {
    let transform = format!("translate({cx},{cy}) rotate({deg})");
    html! {
      <ellipse cx="0" cy="0" rx={rx.to_string()} ry={ry.to_string()}
        fill={color.to_string()} opacity="0.9" transform={transform} />
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}