use crate::{
    AccountId, ProfileCard, ProfileDetails, ProfileError, ProfileFace, SEAL_PUBLIC_KEY_LEN,
    SealedDetails, profile_message,
};

fn details() -> ProfileDetails {
    ProfileDetails {
        name: "Louise".to_owned(),
        bio: "Hello".to_owned(),
        avatar: None,
    }
}

fn card() -> ProfileCard {
    ProfileCard {
        username: "louise".to_owned(),
        seal_key: vec![1; SEAL_PUBLIC_KEY_LEN],
        face: ProfileFace::Open(details()),
    }
}

fn sealed_details() -> SealedDetails {
    SealedDetails {
        salt: [4; 32],
        details: details(),
    }
}

fn open(details: ProfileDetails) -> ProfileCard {
    ProfileCard {
        face: ProfileFace::Open(details),
        ..card()
    }
}

#[test]
fn binds_a_profile_to_every_field() {
    let me = AccountId::from_bytes([1; 32]);
    let base = profile_message(&me, &card(), 5);
    let others = [
        ProfileCard {
            username: "louise_p".to_owned(),
            ..card()
        },
        ProfileCard {
            seal_key: vec![2; SEAL_PUBLIC_KEY_LEN],
            ..card()
        },
        open(ProfileDetails {
            name: "Louis".to_owned(),
            ..details()
        }),
        open(ProfileDetails {
            bio: "Bye".to_owned(),
            ..details()
        }),
        open(ProfileDetails {
            avatar: Some([7; 32]),
            ..details()
        }),
        ProfileCard {
            face: ProfileFace::Sealed {
                commitment: [0; 32],
            },
            ..card()
        },
    ];
    for other in others {
        assert_ne!(base, profile_message(&me, &other, 5));
    }
    assert_ne!(base, profile_message(&me, &card(), 6));
}

#[test]
fn accepts_a_well_formed_profile() {
    assert_eq!(card().check(), Ok(()));
    assert!(!card().private());
}

#[test]
fn refuses_a_username_with_capitals_spaces_or_the_wrong_length() {
    for username in ["Louise", "lou ise", "lo", &"a".repeat(31), "louise!"] {
        let mut bad = card();
        bad.username = username.to_owned();
        assert_eq!(bad.check(), Err(ProfileError::Username));
    }
}

#[test]
fn refuses_an_empty_name_or_a_long_bio() {
    let nameless = ProfileDetails {
        name: "  ".to_owned(),
        ..details()
    };
    assert_eq!(nameless.check(), Err(ProfileError::Name));
    let chatty = ProfileDetails {
        bio: "a".repeat(151),
        ..details()
    };
    assert_eq!(chatty.check(), Err(ProfileError::Bio));
}

#[test]
fn refuses_a_seal_key_that_is_not_ml_kem_sized() {
    let mut bad = card();
    bad.seal_key = vec![1; 32];
    assert_eq!(bad.check(), Err(ProfileError::SealKey));
}

#[test]
fn hides_the_details_of_a_private_profile_behind_a_commitment() {
    let face = sealed_details()
        .face()
        .unwrap_or_else(|e| unreachable!("{e}"));
    let other = SealedDetails {
        salt: [5; 32],
        ..sealed_details()
    }
    .face();
    assert!(matches!(face, ProfileFace::Sealed { .. }));
    assert_ne!(Ok(face.clone()), other);
    let private = ProfileCard { face, ..card() };
    assert!(private.private());
    assert_eq!(private.check(), Ok(()));
}

#[test]
fn reads_back_sealed_details_and_finds_the_same_commitment() {
    let opened = SealedDetails::from_bytes(&sealed_details().to_bytes());
    let opened = opened.unwrap_or_else(|e| unreachable!("{e}"));
    assert_eq!(opened.face(), sealed_details().face());
}

#[test]
fn refuses_to_seal_details_that_break_the_profile_rules() {
    let nameless = SealedDetails {
        salt: [4; 32],
        details: ProfileDetails {
            name: String::new(),
            ..details()
        },
    };
    assert_eq!(nameless.face(), Err(ProfileError::Name));
}
