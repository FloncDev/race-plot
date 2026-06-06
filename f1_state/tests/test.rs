use f1_state::*;

#[test]
fn test_simple_merge() {
    let mut main = serde_json::json!({
        "drivers": {
            "1": {
                "status": 0,
            },
            "2": {
                "status": 16,
            },
        }
    });

    let delta = serde_json::json!({
        "drivers": {
            "1": {
                "status": 32,
            },
        }
    });

    merge_json(&mut main, delta).unwrap();

    assert_eq!(
        main,
        serde_json::json!({
            "drivers": {
                "1": {
                    "status": 32,
                },
                "2": {
                    "status": 16,
                },
            }
        })
    );
}

#[test]
fn test_nested_merge() {
    let mut main = serde_json::json!({
        "drivers": {
            "1": {
                "interval": {
                    "catching": false,
                },
            }
        }
    });

    let delta = serde_json::json!({
        "drivers": {
            "1": {
                "interval": {
                    "catching": true,
                },
            }
        }
    });

    merge_json(&mut main, delta).unwrap();

    assert_eq!(
        main,
        serde_json::json!({
            "drivers": {
                "1": {
                    "interval": {
                        "catching": true,
                    },
                }
            }
        })
    );
}

#[test]
fn test_array_merge() {
    let mut main = serde_json::json!({
        "drivers": {
            "1": {
                "sectors": [
                    { "status": 64 },
                    { "status": 64 },
                    { "status": 0 }
                ]
            }
        }
    });

    let delta = serde_json::json!({
        "drivers": {
            "1": {
                "sectors": {
                    "2": {
                        "status": 64
                    }
                }
            }
        }
    });

    merge_json(&mut main, delta).unwrap();

    assert_eq!(
        main,
        serde_json::json!({
            "drivers": {
                "1": {
                    "sectors": [
                        { "status": 64 },
                        { "status": 64 },
                        { "status": 64 }
                    ]
                }
            }
        })
    );
}

#[test]
fn test_new_array_index() {
    let mut main = serde_json::json!({
        "drivers": {
            "1": {
                "sectors": [
                    { "status": 64 },
                    { "status": 64 },
                    { "status": 0 }
                ]
            }
        }
    });

    let delta = serde_json::json!({
        "drivers": {
            "1": {
                "sectors": {
                    "3": {
                        "status": 0
                    }
                }
            }
        }
    });

    merge_json(&mut main, delta).unwrap();

    assert_eq!(
        main,
        serde_json::json!({
            "drivers": {
                "1": {
                    "sectors": [
                        { "status": 64 },
                        { "status": 64 },
                        { "status": 0 },
                        { "status": 0 }
                    ]
                }
            }
        })
    );
}

#[test]
fn test_invalid_array_index() {
    let mut main = serde_json::json!({
        "drivers": {
            "1": {
                "sectors": [
                    { "status": 64 },
                    { "status": 64 },
                    { "status": 0 }
                ]
            }
        }
    });

    let delta = serde_json::json!({
        "drivers": {
            "1": {
                "sectors": {
                    "5": {
                        "status": 0
                    }
                }
            }
        }
    });

    let result = merge_json(&mut main, delta);

    assert!(matches!(
        result,
        Err(MergeError::InvalidArrayIndex { index: 5, key }) if key == "5"
    ));
}
