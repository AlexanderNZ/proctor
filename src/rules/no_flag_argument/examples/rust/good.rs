// Code that F2 no-flag-argument must leave alone. No line ends with the expect marker. This file
// is test data: it is not compiled.

fn a_private_function(flag: bool) {
    if flag {
        on();
    } else {
        off();
    }
}

pub(crate) fn a_crate_function(flag: bool) {
    if flag {
        on();
    } else {
        off();
    }
}

pub(super) fn a_parent_module_function(flag: bool) {
    if flag {
        on();
    } else {
        off();
    }
}

pub(in crate::store) fn a_path_function(flag: bool) {
    if flag {
        on();
    } else {
        off();
    }
}

impl Trait for Type {
    // The trait fixes the signature, so the method is not two functions by choice.
    pub fn a_trait_method(&self, flag: bool) {
        if flag {
            on();
        } else {
            off();
        }
    }
}

impl<T> Trait for Wrapper<T> {
    pub fn a_generic_trait_method(&self, flag: bool) {
        if flag {
            on();
        } else {
            off();
        }
    }
}

pub fn a_body_with_no_else(flag: bool) {
    if flag {
        on();
    }
}

pub fn an_if_with_an_else_that_is_followed_by_more(flag: bool) {
    if flag {
        on();
    } else {
        off();
    }
    finish();
}

pub fn a_body_that_starts_with_a_guard_and_goes_on(dry_run: bool) -> Result<(), Error> {
    if dry_run {
        return Ok(());
    }
    write()?;
    Ok(())
}

pub fn a_body_that_starts_with_a_guard_with_an_else_and_goes_on(flag: bool) {
    prepare();
    if flag {
        on();
    } else {
        off();
    }
}

pub fn the_boolean_is_used_later(flag: bool) {
    if flag {
        on();
    } else {
        off();
    }
    record(flag);
}

pub fn the_boolean_is_passed_on(flag: bool) {
    log(flag);
    if flag {
        on();
    } else {
        off();
    }
}

pub fn the_boolean_is_stored(flag: bool) -> Setting {
    let setting = Setting { flag };
    if flag {
        setting.on();
    } else {
        setting.off();
    }
    setting
}

pub fn the_condition_is_a_field(&self, flag: bool) {
    if self.flag {
        on();
    } else {
        off();
    }
}

pub fn the_condition_is_a_call(flag: bool) {
    if ready() {
        on();
    } else {
        off();
    }
}

pub fn the_condition_has_more_than_the_flag(flag: bool, other: bool) {
    if flag && other {
        on();
    } else {
        off();
    }
}

pub fn the_condition_is_a_comparison(count: u32) {
    if count > 3 {
        on();
    } else {
        off();
    }
}

pub fn the_parameter_is_not_a_boolean(count: u32) {
    if count {
        on();
    } else {
        off();
    }
}

pub fn the_parameter_is_an_optional_boolean(flag: Option<bool>) {
    if flag {
        on();
    } else {
        off();
    }
}

pub fn the_condition_is_a_pattern(flag: bool, value: Option<u8>) {
    if let Some(found) = value {
        use_it(found);
    } else {
        ignore();
    }
}

pub fn the_flag_is_in_a_match(flag: bool) {
    match flag {
        true => on(),
        false => off(),
    }
}
