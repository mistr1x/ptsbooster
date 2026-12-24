use std::ffi::c_char;

// Return static identifiers. The renderer owns localized text and hero names.
#[no_mangle]
pub extern "C" fn lane_action(
    hp: i32,
    mana: i32,
    foes: i32,
    allies: i32,
    gap: i32,
    reach: i32,
    theirs: i32,
    enemy_hp: i32,
    hit: bool,
    lost: bool,
    disabled: bool,
    no_escape: bool,
    spent: bool,
    wait: bool,
    behind: bool,
    fragile: bool,
) -> *const c_char {
    let in_range = gap <= reach;
    let result = if hit || hp < 45 {
        c"retreat"
    } else if foes > allies + 1 {
        c"numbers"
    } else if lost && allies == 0 {
        c"fog"
    } else if disabled {
        c"control"
    } else if no_escape || hp < 65 || mana < 15 {
        c"distance"
    } else if gap > 1150 {
        c"far"
    } else if spent && in_range {
        c"after_cast"
    } else if spent {
        c"outside"
    } else if wait {
        c"wait"
    } else if behind {
        c"farm"
    } else if (1..=35).contains(&enemy_hp) && in_range && hp >= 75 {
        c"low"
    } else if in_range && gap > theirs + 60 {
        c"range"
    } else if in_range && allies >= foes {
        c"advantage"
    } else if in_range
        && hp >= 85
        && theirs <= reach
        && if enemy_hp > 0 {
            enemy_hp <= 55
        } else {
            fragile
        }
    {
        c"harass"
    } else if theirs > reach + 100 && gap <= theirs + 150 {
        c"aggro"
    } else {
        c"hold"
    };
    result.as_ptr()
}
