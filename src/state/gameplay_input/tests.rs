use super::*;

#[test]
fn overlays_reject_gameplay_actions_but_accept_event_responses_and_pause() {
    let gameplay_action = UiAction::EndTurn;
    let pause_action = UiAction::OpenPauseMenu;
    let response = UiAction::ResolveEventChoice {
        event_id: 1,
        choice_index: 0,
    };

    assert!(!action_allowed_while_blocked(true, &gameplay_action));
    assert!(action_allowed_while_blocked(true, &pause_action));
    assert!(action_allowed_while_blocked(true, &response));
    assert!(action_allowed_while_blocked(false, &gameplay_action));
}
