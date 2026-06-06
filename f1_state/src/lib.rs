use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct State {
    pub timing_data: Value,
}

#[derive(thiserror::Error, Debug)]
pub enum MergeError {
    #[error("Invalid array index {index} for key {key}")]
    InvalidArrayIndex { index: usize, key: String },
}

pub fn merge_json(main: &mut Value, delta: Value) -> Result<(), MergeError> {
    match (main, delta) {
        (Value::Object(main_map), Value::Object(delta_map)) => {
            for (key, delta_value) in delta_map {
                if let Some(main_value) = main_map.get_mut(&key) {
                    merge_json(main_value, delta_value)?;
                } else {
                    main_map.insert(key.clone(), delta_value.clone());
                }
            }
        }
        // After the first update, updates are sent as an object with array indices as keys
        (Value::Array(main_array), Value::Object(delta_map)) => {
            for (key, delta_value) in delta_map {
                if let Ok(index) = key.parse::<usize>() {
                    if index < main_array.len() {
                        merge_json(&mut main_array[index], delta_value)?;
                    } else if index == main_array.len() {
                        main_array.push(delta_value.clone());
                    } else {
                        return Err(MergeError::InvalidArrayIndex { index, key });
                    }
                }
            }
        }
        (main_val, delta_val) => {
            *main_val = delta_val;
        }
    }

    Ok(())
}

impl State {
    pub fn new() -> Self {
        Self {
            timing_data: Value::Null,
        }
    }

    pub fn apply_delta(&mut self, msg_type: &str, delta: Value) -> Result<(), MergeError> {
        match msg_type {
            "TimingData" => merge_json(&mut self.timing_data, delta)?,
            _ => {}
        };

        Ok(())
    }
}
