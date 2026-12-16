use bevy::{input::InputSystems, prelude::*};

/// The complete input vocabulary available to a game.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Button {
    Up,
    Down,
    Left,
    Right,
    FaceBottom,
    FaceRight,
    FaceLeft,
    FaceTop,
    Start,
    Select,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Player {
    One,
    Two,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Slot {
    #[default]
    Open,
    Joined,
    Disconnected,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Device {
    Keyboard(usize),
    Pad(Entity),
}

#[derive(Default)]
struct Port {
    device: Option<Device>,
    status: Slot,
    buttons: ButtonInput<Button>,
}

/// Updated in PreUpdate after Bevy input. Read the same snapshot throughout Update.
#[derive(Resource, Default)]
pub struct Controllers {
    ports: [Port; 2],
    shared: ButtonInput<Button>,
    home: bool,
}

impl Controllers {
    /// Whether the port is open, assigned, or awaiting a replacement.
    pub fn slot(&self, player: Player) -> Slot {
        self.ports[player as usize].status
    }

    /// Held buttons and press/release edges for a single player.
    pub fn buttons(&self, player: Player) -> &ButtonInput<Button> {
        &self.ports[player as usize].buttons
    }

    /// For single-controller software like the ARM simulator, even before Start.
    pub fn shared(&self) -> &ButtonInput<Button> {
        &self.shared
    }

    /// Escape, or hold Select and press Start on the same device.
    pub fn home_requested(&self) -> bool {
        self.home
    }

    /// Pause gameplay until an unassigned device presses Start to reclaim the slot.
    pub fn needs_reconnect(&self) -> bool {
        self.ports
            .iter()
            .any(|port| port.status == Slot::Disconnected)
    }

    /// Release both assignments when returning to a new lobby.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<Controllers>()
        .add_systems(PreUpdate, sample.after(InputSystems));
}

// Two independent keyboard layouts make the multiplayer API usable without pads.
const START: [KeyCode; 2] = [KeyCode::Enter, KeyCode::KeyP];
const SELECT: [KeyCode; 2] = [KeyCode::Backspace, KeyCode::KeyY];
const MAP: [(Button, GamepadButton, [KeyCode; 2]); 10] = {
    use KeyCode::*;
    [
        (Button::Up, GamepadButton::DPadUp, [ArrowUp, KeyI]),
        (Button::Down, GamepadButton::DPadDown, [ArrowDown, KeyK]),
        (Button::Left, GamepadButton::DPadLeft, [ArrowLeft, KeyJ]),
        (Button::Right, GamepadButton::DPadRight, [ArrowRight, KeyL]),
        (Button::FaceBottom, GamepadButton::South, [KeyZ, KeyN]),
        (Button::FaceRight, GamepadButton::East, [KeyX, KeyM]),
        (Button::FaceLeft, GamepadButton::West, [KeyA, KeyU]),
        (Button::FaceTop, GamepadButton::North, [KeyS, KeyO]),
        (Button::Start, GamepadButton::Start, START),
        (Button::Select, GamepadButton::Select, SELECT),
    ]
};

fn sample(
    keyboard: Res<ButtonInput<KeyCode>>,
    pads: Query<(Entity, &Gamepad)>,
    mut controls: ResMut<Controllers>,
) {
    let controls = &mut *controls;
    controls.home = keyboard.just_pressed(KeyCode::Escape);
    for port in &mut controls.ports {
        port.buttons.clear();
        if let Some(Device::Pad(id)) = port.device
            && pads.get(id).is_err()
        {
            port.device = None;
            port.status = Slot::Disconnected;
            port.buttons.release_all();
        }
    }

    let devices = [Device::Keyboard(0), Device::Keyboard(1)]
        .into_iter()
        .chain(pads.iter().map(|(id, _)| Device::Pad(id)));
    for device in devices {
        let (start, select) = match device {
            Device::Keyboard(i) => (keyboard.just_pressed(START[i]), keyboard.pressed(SELECT[i])),
            Device::Pad(id) => {
                let (_, pad) = pads.get(id).unwrap();
                (
                    pad.just_pressed(GamepadButton::Start),
                    pad.pressed(GamepadButton::Select),
                )
            }
        };
        if !start {
            continue;
        }
        if select {
            controls.home = true;
            continue;
        }
        if controls.ports.iter().any(|p| p.device == Some(device)) {
            continue;
        }
        // Reclaim a lost player before adding a new one. Never reshuffle active slots.
        let ports = &mut controls.ports;
        if let Some(index) = ports
            .iter()
            .position(|p| p.status == Slot::Disconnected)
            .or_else(|| ports.iter().position(|p| p.status == Slot::Open))
        {
            ports[index].device = Some(device);
            ports[index].status = Slot::Joined;
        }
    }

    controls.shared.clear();
    for (button, pad_button, keys) in MAP {
        let keyboard_state = |i: usize| (keyboard.pressed(keys[i]), keyboard.just_pressed(keys[i]));
        let pad_state = |pad: &Gamepad| (pad.pressed(pad_button), pad.just_pressed(pad_button));
        for port in &mut controls.ports {
            let state = match port.device {
                Some(Device::Keyboard(i)) => keyboard_state(i),
                Some(Device::Pad(id)) => pad_state(pads.get(id).unwrap().1),
                None => continue,
            };
            apply(&mut port.buttons, button, state);
        }
        let shared = pads
            .iter()
            .fold(keyboard_state(0), |(held, tap), (_, pad)| {
                let (down, edge) = pad_state(pad);
                (held || down, tap || edge)
            });
        apply(&mut controls.shared, button, shared);
    }
}

// A fast tap can start and finish between two updates.
fn apply(buttons: &mut ButtonInput<Button>, button: Button, (held, tap): (bool, bool)) {
    if held || tap {
        buttons.press(button);
    }
    if !held {
        buttons.release(button);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> App {
        let mut app = App::new();
        app.init_resource::<ButtonInput<KeyCode>>();
        install(&mut app);
        app
    }

    fn pad(app: &mut App, entity: Entity, buttons: &[GamepadButton]) {
        let mut gamepad = app.world_mut().get_mut::<Gamepad>(entity).unwrap();
        gamepad.digital_mut().reset_all();
        for &button in buttons {
            gamepad.digital_mut().press(button);
        }
    }

    fn sample(app: &mut App) -> &Controllers {
        app.update();
        app.world().resource::<Controllers>()
    }

    #[test]
    fn start_order_owns_slots_and_extra_devices_cannot_take_over() {
        let mut app = app();
        let a = app.world_mut().spawn(Gamepad::default()).id();
        let b = app.world_mut().spawn(Gamepad::default()).id();
        let extra = app.world_mut().spawn(Gamepad::default()).id();
        pad(&mut app, a, &[GamepadButton::South]);
        assert_eq!(sample(&mut app).slot(Player::One), Slot::Open);
        pad(&mut app, b, &[GamepadButton::Start]);
        let c = sample(&mut app);
        assert_eq!(c.slot(Player::One), Slot::Joined);
        assert_eq!(c.slot(Player::Two), Slot::Open);
        assert!(!c.buttons(Player::One).pressed(Button::FaceBottom));
        pad(&mut app, b, &[GamepadButton::Start, GamepadButton::West]);
        assert_eq!(sample(&mut app).slot(Player::Two), Slot::Open);
        pad(
            &mut app,
            a,
            &[GamepadButton::Start, GamepadButton::DPadRight],
        );
        let c = sample(&mut app);
        assert!(c.buttons(Player::One).pressed(Button::FaceLeft));
        assert!(c.buttons(Player::Two).pressed(Button::Right));
        pad(
            &mut app,
            extra,
            &[GamepadButton::Start, GamepadButton::North],
        );
        let c = sample(&mut app);
        for player in [Player::One, Player::Two] {
            assert!(!c.buttons(player).pressed(Button::FaceTop));
        }
    }

    #[test]
    fn disconnected_slot_releases_buttons_and_is_reclaimed_before_an_open_slot() {
        let mut app = app();
        let id = app.world_mut().spawn(Gamepad::default()).id();
        pad(&mut app, id, &[GamepadButton::Start, GamepadButton::East]);
        assert!(
            sample(&mut app)
                .buttons(Player::One)
                .pressed(Button::FaceRight)
        );
        app.world_mut().despawn(id);
        let c = sample(&mut app);
        assert!(c.needs_reconnect());
        assert!(c.buttons(Player::One).just_released(Button::FaceRight));
        let new = app.world_mut().spawn(Gamepad::default()).id();
        pad(&mut app, new, &[GamepadButton::DPadUp]);
        assert_eq!(sample(&mut app).slot(Player::One), Slot::Disconnected);
        pad(
            &mut app,
            new,
            &[GamepadButton::Start, GamepadButton::DPadUp],
        );
        let c = sample(&mut app);
        assert!(!c.needs_reconnect());
        assert!(c.buttons(Player::One).pressed(Button::Up));
        assert_eq!(c.slot(Player::Two), Slot::Open);
    }

    #[test]
    fn two_keyboard_layouts_are_independent_and_preserve_short_taps() {
        let mut app = app();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::KeyP);
        keys.press(KeyCode::KeyL);
        let c = sample(&mut app);
        assert!(c.buttons(Player::One).just_pressed(Button::Right));
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.clear();
        keys.press(KeyCode::Enter);
        keys.press(KeyCode::KeyZ);
        keys.release(KeyCode::KeyZ);
        let c = sample(&mut app);
        assert!(c.buttons(Player::One).pressed(Button::Right));
        assert!(!c.buttons(Player::One).just_pressed(Button::Right));
        assert!(c.buttons(Player::Two).just_pressed(Button::FaceBottom));
        assert!(c.buttons(Player::Two).just_released(Button::FaceBottom));
        assert!(!c.buttons(Player::Two).pressed(Button::FaceBottom));
        assert!(!c.buttons(Player::Two).pressed(Button::Right));
    }

    #[test]
    fn system_chord_does_not_join_and_triggers_are_ignored() {
        let mut app = app();
        let id = app.world_mut().spawn(Gamepad::default()).id();
        pad(
            &mut app,
            id,
            &[GamepadButton::LeftTrigger, GamepadButton::RightTrigger2],
        );
        assert_eq!(sample(&mut app).shared().get_pressed().len(), 0);
        pad(&mut app, id, &[GamepadButton::Select, GamepadButton::Start]);
        let c = sample(&mut app);
        assert!(c.home_requested());
        assert_eq!(c.slot(Player::One), Slot::Open);
    }

    #[test]
    fn shared_input_keeps_a_button_held_across_device_changes() {
        let mut app = app();
        let id = app.world_mut().spawn(Gamepad::default()).id();
        pad(&mut app, id, &[GamepadButton::South]);
        assert!(sample(&mut app).shared().just_pressed(Button::FaceBottom));
        pad(&mut app, id, &[]);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyZ);
        let shared = sample(&mut app).shared();
        assert!(shared.pressed(Button::FaceBottom));
        assert!(!shared.just_pressed(Button::FaceBottom));
        assert!(!shared.just_released(Button::FaceBottom));
    }
}
