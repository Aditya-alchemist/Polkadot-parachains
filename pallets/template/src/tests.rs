use crate::{mock::*, Error, Something};
use frame::testing_prelude::*;

#[test]
fn it_works_for_default_value() {
    new_test_ext().execute_with(|| {
        // Dispatch a signed extrinsic.
        assert_ok!(Template::do_something(RuntimeOrigin::signed(1), 42));
        // Read pallet storage and assert an expected result.
        assert_eq!(Something::<Test>::get().map(|v| v.block_number), Some(42));
    });
}

#[test]
fn zero_value_is_rejected() {
    new_test_ext().execute_with(|| {
        assert_noop!(
            Template::do_something(RuntimeOrigin::signed(1), 0),
            Error::<Test>::ZeroNotAllowed
        );
    });
}

#[test]
fn correct_error_for_none_value() {
    new_test_ext().execute_with(|| {
        // Ensure the expected error is thrown when no value is present.
        assert_noop!(
            Template::cause_error(RuntimeOrigin::signed(1)),
            Error::<Test>::NoneValue
        );
    });
}
