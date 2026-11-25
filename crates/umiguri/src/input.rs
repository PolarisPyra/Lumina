//! UMIGURI 38-sensor keyboard input model (`I1` in `game_pretty.js` lines 1027–1183).
//!
//! - Sensors `0..32`: 16 ground lanes, 2 sensors per lane (`lane = sensor / 2`).
//! - Sensors `32..38`: 6 vertical AIR infrared sensors.
//! - Each frame shifts `state[i] = (state[i] >> 1) | (pressed[i] ? 2 : 0)`:
//!   - `state == 2`: rising edge (`aR`)
//!   - `state & 2 != 0`: held (`oR`)
//!   - `state == 1`: falling edge (`lR`)

/// Number of ground slider sensors (2 per lane across 16 lanes).
pub const GROUND_SENSOR_COUNT: usize = 32;
/// Number of vertical AIR sensors.
pub const AIR_SENSOR_COUNT: usize = 6;
/// Total sensors (`32 + 6 = 38`).
pub const TOTAL_SENSORS: usize = GROUND_SENSOR_COUNT + AIR_SENSOR_COUNT;

/// Runtime 38-sensor input state.
#[derive(Debug, Clone)]
pub struct InputState {
    /// Currently physically held keys (updated by `key_down` / `key_up`).
    raw_pressed: [bool; TOTAL_SENSORS],
    /// Per-frame 2-bit edge shift register (`s[0..38]`).
    state: [u8; TOTAL_SENSORS],
    /// Previous frame's AIR sensor bitmask for `air_move()` (`hR`).
    prev_air_held: bool,
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            raw_pressed: [false; TOTAL_SENSORS],
            state: [0; TOTAL_SENSORS],
            prev_air_held: false,
        }
    }
}

impl InputState {
    /// Clears all pressed keys and edge states (e.g., on focus loss or seek).
    pub fn clear(&mut self) {
        self.raw_pressed = [false; TOTAL_SENSORS];
        self.state = [0; TOTAL_SENSORS];
        self.prev_air_held = false;
    }

    /// Maps a GPUI key name (e.g. `"a"`, `"1"`, `","`, `"."`) to a sensor index using `keymap`.
    #[must_use]
    pub fn sensor_for_key(keymap: &str, key: &str) -> Option<usize> {
        let mut chars = key.chars();
        let ch = chars.next()?;
        if chars.next().is_some() {
            return None;
        }
        let target = ch.to_ascii_uppercase();
        keymap.chars().take(TOTAL_SENSORS).position(|k| k.to_ascii_uppercase() == target)
    }

    /// Handles a key-down event. Returns `true` if the key matched a UMIGURI sensor.
    pub fn on_key_down(&mut self, keymap: &str, key: &str) -> bool {
        if let Some(idx) = Self::sensor_for_key(keymap, key) {
            self.raw_pressed[idx] = true;
            true
        } else {
            false
        }
    }

    /// Handles a key-up event. Returns `true` if the key matched a UMIGURI sensor.
    pub fn on_key_up(&mut self, keymap: &str, key: &str) -> bool {
        if let Some(idx) = Self::sensor_for_key(keymap, key) {
            self.raw_pressed[idx] = false;
            true
        } else {
            false
        }
    }

    /// Directly sets a sensor's physical pressed state (useful for tests or virtual controllers).
    pub fn set_sensor(&mut self, sensor: usize, pressed: bool) {
        if sensor < TOTAL_SENSORS {
            self.raw_pressed[sensor] = pressed;
        }
    }

    /// Advances the 2-bit shift register by one frame (`I1` update).
    pub fn step_frame(&mut self) {
        self.prev_air_held = self.air_held();
        for i in 0..TOTAL_SENSORS {
            self.state[i] = (self.state[i] >> 1) | if self.raw_pressed[i] { 2 } else { 0 };
        }
    }

    /// Rising edge (`2 === s[i]`, just pressed this frame).
    #[must_use]
    pub const fn rising(&self, sensor: usize) -> bool {
        sensor < TOTAL_SENSORS && self.state[sensor] == 2
    }

    /// Held (`(s[i] & 2) != 0`).
    #[must_use]
    pub const fn held(&self, sensor: usize) -> bool {
        sensor < TOTAL_SENSORS && (self.state[sensor] & 2) != 0
    }

    /// Falling edge (`1 === s[i]`, just released this frame).
    #[must_use]
    pub const fn falling(&self, sensor: usize) -> bool {
        sensor < TOTAL_SENSORS && self.state[sensor] == 1
    }

    /// Whether either sensor of ground `lane` (`0..16`) is currently held.
    #[must_use]
    pub const fn lane_held(&self, lane: usize) -> bool {
        lane < 16 && (self.held(lane * 2) || self.held(lane * 2 + 1))
    }

    /// Whether any AIR sensor (`32..38`) had a rising or falling edge this frame (`I1._R()`).
    #[must_use]
    pub fn air_edge(&self) -> bool {
        (GROUND_SENSOR_COUNT..TOTAL_SENSORS).any(|i| self.state[i] == 2 || self.state[i] == 1)
    }

    /// Whether any AIR sensor (`32..38`) is currently held (`I1.uR()`).
    #[must_use]
    pub fn air_held(&self) -> bool {
        (GROUND_SENSOR_COUNT..TOTAL_SENSORS).any(|i| (self.state[i] & 2) != 0)
    }

    /// Continuous AIR beam movement while hand remains in air (`I1.hR()`).
    #[must_use]
    pub fn air_move(&self) -> bool {
        self.air_held() && self.prev_air_held && self.air_edge()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::DEFAULT_KEYMAP;

    #[test]
    fn default_keymap_maps_ground_lanes_and_air_sensors() {
        assert_eq!(InputState::sensor_for_key(DEFAULT_KEYMAP, "1"), Some(0));
        assert_eq!(InputState::sensor_for_key(DEFAULT_KEYMAP, "a"), Some(1));
        assert_eq!(InputState::sensor_for_key(DEFAULT_KEYMAP, "9"), Some(31));
        assert_eq!(InputState::sensor_for_key(DEFAULT_KEYMAP, "0"), Some(32));
        assert_eq!(InputState::sensor_for_key(DEFAULT_KEYMAP, "."), Some(37));
        assert_eq!(InputState::sensor_for_key(DEFAULT_KEYMAP, "space"), None);
    }

    #[test]
    fn shift_register_tracks_rising_held_and_falling_edges() {
        let mut input = InputState::default();
        assert!(input.on_key_down(DEFAULT_KEYMAP, "1"));
        input.step_frame();
        assert!(input.rising(0));
        assert!(input.held(0));
        assert!(!input.falling(0));
        assert!(input.lane_held(0));

        input.step_frame();
        assert!(!input.rising(0));
        assert!(input.held(0));

        assert!(input.on_key_up(DEFAULT_KEYMAP, "1"));
        input.step_frame();
        assert!(!input.held(0));
        assert!(input.falling(0));
    }
}
