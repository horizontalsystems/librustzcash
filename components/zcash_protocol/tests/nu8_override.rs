//! HS NU8 bridge: the runtime NU8 activation height. A separate test binary, so writing the
//! process-global override cannot race the unit tests that read the compiled-in heights.
#![cfg(feature = "hs-runtime-nu8")]

use std::sync::Mutex;

use zcash_protocol::consensus::{
    BlockHeight, BranchId, MAIN_NETWORK, NetworkType, NetworkUpgrade, Nu8OverrideError, Parameters,
    TEST_NETWORK, nu8_activation_height_default, nu8_activation_height_override,
    set_nu8_activation_height_override,
};

/// The tests in this binary share the override; run them one at a time.
static LOCK: Mutex<()> = Mutex::new(());

fn clear() {
    set_nu8_activation_height_override(NetworkType::Main, None).unwrap();
    set_nu8_activation_height_override(NetworkType::Test, None).unwrap();
}

#[test]
fn override_moves_branch_selection_and_clear_restores_the_constant() {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear();

    let height = BlockHeight::from_u32(4_720_144);
    set_nu8_activation_height_override(NetworkType::Test, Some(height)).unwrap();
    assert_eq!(
        TEST_NETWORK.activation_height(NetworkUpgrade::Nu8),
        Some(height)
    );
    assert_eq!(
        BranchId::for_height(&TEST_NETWORK, height - 1),
        BranchId::Nu7
    );
    assert_eq!(BranchId::for_height(&TEST_NETWORK, height), BranchId::Nu8);
    assert_eq!(
        nu8_activation_height_override(NetworkType::Test),
        Some(height)
    );
    assert_eq!(
        nu8_activation_height_default(NetworkType::Test),
        Some(BlockHeight::from_u32(4_726_000))
    );

    set_nu8_activation_height_override(NetworkType::Test, None).unwrap();
    assert_eq!(
        TEST_NETWORK.activation_height(NetworkUpgrade::Nu8),
        Some(BlockHeight::from_u32(4_726_000))
    );
    assert_eq!(nu8_activation_height_override(NetworkType::Test), None);
}

#[test]
fn mainnet_and_testnet_are_independent() {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear();

    let height = BlockHeight::from_u32(3_700_000);
    set_nu8_activation_height_override(NetworkType::Main, Some(height)).unwrap();
    assert_eq!(
        MAIN_NETWORK.activation_height(NetworkUpgrade::Nu8),
        Some(height)
    );
    assert_eq!(BranchId::for_height(&MAIN_NETWORK, height), BranchId::Nu8);
    assert_eq!(
        TEST_NETWORK.activation_height(NetworkUpgrade::Nu8),
        Some(BlockHeight::from_u32(4_726_000))
    );
    clear();
    assert_eq!(MAIN_NETWORK.activation_height(NetworkUpgrade::Nu8), None);
}

#[test]
fn rejects_heights_not_after_nu7_and_regtest() {
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    clear();

    let nu7 = TEST_NETWORK.activation_height(NetworkUpgrade::Nu7).unwrap();
    assert_eq!(
        set_nu8_activation_height_override(NetworkType::Test, Some(nu7)),
        Err(Nu8OverrideError::NotAfterNu7)
    );
    assert_eq!(nu8_activation_height_override(NetworkType::Test), None);
    set_nu8_activation_height_override(NetworkType::Test, Some(nu7 + 1)).unwrap();
    assert_eq!(
        nu8_activation_height_override(NetworkType::Test),
        Some(nu7 + 1)
    );

    assert_eq!(
        set_nu8_activation_height_override(NetworkType::Regtest, Some(BlockHeight::from_u32(10))),
        Err(Nu8OverrideError::UnsupportedNetwork)
    );
    clear();
}
