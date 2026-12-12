#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use rust_decimal::prelude::*;
use std::cell::RefCell;
use std::error::Error;
use std::f32::consts::PI;
use std::rc::Rc;

use slint::ToSharedString;

struct CalculatorState {
    current_string: String,
    previous_decimal: Option<Decimal>,
    operator: Option<char>,
}

impl Default for CalculatorState {
    fn default() -> Self {
        Self {
            operator: None,
            previous_decimal: None,
            current_string: String::from("0"),
        }
    }
}

impl CalculatorState {
    fn push_digit(&mut self, digit: char) {
        if self.current_string == "0" {
            self.current_string = String::from(digit);
        } else {
            self.current_string.push(digit);
        }
    }

    fn pi(&mut self) {
        self.current_string = (PI).to_string();
    }

    fn set_operator(&mut self, operator: char) {
        if self.previous_decimal.is_some() && !self.current_string.is_empty() {
            self.calculate();
        }

        self.previous_decimal = Some(self.parse_current());
        self.current_string = String::from("0");
        self.operator = Some(operator);
    }

    fn parse_current(&self) -> Decimal {
        return Decimal::from_str(&self.current_string).unwrap_or(Decimal::ZERO);
    }

    fn toggle_decimal(&mut self) {
        if self.current_string.ends_with(".") {
            self.current_string = self.current_string.replace(".", "");
        } else if !self.current_string.contains(".") {
            self.current_string = format!("{}.", self.current_string);
        }
        // No useful behavior for "." if "5.4" was already typed
    }

    fn toggle_sign(&mut self) {
        if self.current_string == "0" {
            return;
        };
        if self.current_string.starts_with("-") {
            self.current_string = self.current_string.replace("-", "");
        } else {
            self.current_string = format!("-{}", self.current_string);
        }
    }

    fn calculate(&mut self) {
        let Some(previous) = self.previous_decimal else {
            return;
        };

        let Some(operator) = self.operator else {
            return;
        };
        let current = self.parse_current();
        let mut new_current = Decimal::ZERO;
        match operator {
            '+' => {
                new_current = previous + current;
            }
            '-' => {
                new_current = previous - current;
            }
            '/' => {
                if current == Decimal::ZERO {
                    return;
                };
                new_current = previous / current;
            }
            '*' => {
                new_current = previous * current;
            }
            _ => {}
        }
        self.current_string = new_current.to_string();
        self.previous_decimal = None;
        self.operator = None;
    }

    fn reset(&mut self) {
        *self = Self::default();
    }
}

slint::include_modules!();

fn main() -> Result<(), Box<dyn Error>> {
    let ui = AppWindow::new()?;
    let state = Rc::new(RefCell::new(CalculatorState::default()));

    let bind = |action: fn(&mut CalculatorState)| {
        let state = state.clone();
        let ui_weak = ui.as_weak();
        move || {
            let mut borrowed = state.borrow_mut();
            action(&mut borrowed);
            if let Some(ui) = ui_weak.upgrade() {
                sync_state(&ui, &borrowed);
            }
        }
    };

    let bind_str = |action: fn(&mut CalculatorState, char)| {
        let state = state.clone();
        let ui_weak = ui.as_weak();
        move |c: slint::SharedString| {
            if let Some(ch) = c.chars().next() {
                let mut borrowed = state.borrow_mut();
                action(&mut borrowed, ch);
                if let Some(ui) = ui_weak.upgrade() {
                    sync_state(&ui, &borrowed);
                }
            }
        }
    };

    ui.on_number_pressed(bind_str(CalculatorState::push_digit));
    ui.on_operator_pressed(bind_str(CalculatorState::set_operator));
    ui.on_equal_pressed(bind(CalculatorState::calculate));
    ui.on_decimal_pressed(bind(CalculatorState::toggle_decimal));
    ui.on_sign_toggle_pressed(bind(CalculatorState::toggle_sign));
    ui.on_pi_pressed(bind(CalculatorState::pi));
    ui.on_reset_pressed(bind(CalculatorState::reset));

    ui.run()?;
    Ok(())
}

fn sync_state(ui: &AppWindow, state: &CalculatorState) {
    ui.set_text(state.current_string.to_shared_string());

    ui.set_prev_text(
        state
            .previous_decimal
            .map_or_else(Default::default, |prev| prev.to_shared_string()),
    );
    ui.set_op(
        state
            .operator
            .map_or_else(Default::default, |op| op.to_shared_string()),
    );
}
