use screen_bright_controller::controller::*;
#[test]
fn only_unplugged_display_failures_count_as_detached() {
    assert!(detached_only(DISCONNECTED));
    assert!(detached_only(&format!(
        "a: {DISCONNECTED}; b: {DISCONNECTED}"
    )));
    assert!(!detached_only(&format!(
        "a: {DISCONNECTED}; b: mock restore failure"
    )));
    assert!(!detached_only(""));
}
#[test]
fn arms_before_write_and_reports_readback() {
    let mut c = Controller::new(Mock::default()).unwrap();
    let result = c.apply_continuous(&["mock-1".into()], 75).unwrap();
    assert_eq!(c.driver.armed, vec!["mock-1"]);
    assert_eq!(c.driver.current["mock-1"][0][0], 30000);
    assert_eq!(result[0].readback_matches, Some(true));
    assert!(c.changed.contains("mock-1"));
}
#[test]
fn refuses_unknown_duplicate_or_unsafe_targets_before_any_write() {
    let mut c = Controller::new(Mock::default()).unwrap();
    assert!(c
        .apply_continuous(&["mock-1".into(), "missing".into()], 75)
        .is_err());
    assert!(c
        .apply_continuous(&["mock-1".into(), "mock-1".into()], 75)
        .is_err());
    assert!(c.apply_continuous(&["mock-1".into()], 9).is_err());
    assert_eq!(c.driver.writes, 0);
    assert!(c.driver.armed.is_empty());
}
#[test]
fn malformed_original_cannot_trigger_reset_or_partially_apply_a_batch() {
    for malformed in [
        vec![],
        vec![vec![0; 256]; 2],
        vec![vec![0; 256]; 4],
        vec![vec![0; 256], vec![0; 255], vec![0; 256]],
        vec![vec![0; 257]; 3],
    ] {
        let mut c = Controller::new(Mock::default()).unwrap();
        c.monitors[1].original = Some(malformed.clone());
        assert!(c
            .apply_continuous(&["mock-1".into(), "mock-2".into()], 75)
            .is_err());
        assert!(c.reset_baseline("mock-2").is_err());
        assert!(c.driver.armed.is_empty());
        assert_eq!(c.driver.writes, 0);
        assert_eq!(c.monitors[1].original.as_ref(), Some(&malformed));

        let mut guard = screen_bright_controller::guard::Guard::new(Mock::default()).unwrap();
        guard.monitors = c.monitors;
        assert!(guard.arm_continuous("mock-2", 10, 0).is_err());
        assert!(guard.armed.is_empty() && guard.continuous.is_empty());
        assert_eq!(guard.driver.writes, 0);
    }
}
#[test]
fn restore_only_changed_display_to_saved_original() {
    let mut c = Controller::new(Mock::default()).unwrap();
    c.restore_all().unwrap();
    assert_eq!(c.driver.writes, 0);
    c.apply_continuous(&["mock-1".into()], 50).unwrap();
    c.restore_all().unwrap();
    assert_eq!(c.driver.restored, vec!["mock-1"]);
    assert_eq!(c.driver.current["mock-1"][0][0], 40000);
    assert!(c.changed.is_empty());
    c.restore_all().unwrap();
    assert_eq!(c.driver.writes, 2);
}
#[test]
fn startup_snapshots_without_writing() {
    let c = Controller::new(Mock::default()).unwrap();
    assert_eq!(c.monitors.len(), 2);
    assert_eq!(c.driver.writes, 0);
    assert!(c.changed.is_empty());
}
