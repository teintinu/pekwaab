//! Evaluates feature flags for one user deterministically.

use crate::entities::{FeatureFlag, FlagAssignment, FlagState};
use crate::ports::FeatureFlagRepository;
use crate::DomainError;

pub const MIN_USER_ID_CHARS: usize = 8;
pub const MAX_USER_ID_CHARS: usize = 128;

pub struct EvaluateFlags<'a> {
    pub flags: &'a dyn FeatureFlagRepository,
}

impl EvaluateFlags<'_> {
    /// Returns one state per flag, in key order.
    ///
    /// Assignment order: disabled → allowlisted → rollout bucket. The bucket is
    /// `fnv1a64(user_id + ":" + key) % 100`, so the same user always sees the same side of an
    /// experiment and different flags vary independently.
    pub fn execute(&self, user_id: &str) -> Result<Vec<FlagState>, DomainError> {
        let user = user_id.trim();
        if !(MIN_USER_ID_CHARS..=MAX_USER_ID_CHARS).contains(&user.chars().count()) {
            return Err(DomainError::Validation(format!(
                "user_id must be {MIN_USER_ID_CHARS}..={MAX_USER_ID_CHARS} characters"
            )));
        }
        let mut flags = self.flags.all();
        flags.sort_by(|a, b| a.key.cmp(&b.key));
        let mut states = Vec::with_capacity(flags.len());
        for flag in flags {
            flag.validate()?;
            let assignment = if !flag.enabled {
                FlagAssignment::Disabled
            } else if flag.allowlist.iter().any(|entry| entry == user) {
                FlagAssignment::Allowlisted
            } else if bucket(user, &flag.key) < u16::from(flag.rollout_percent) {
                FlagAssignment::Rollout
            } else {
                FlagAssignment::NotInRollout
            };
            states.push(FlagState {
                key: flag.key,
                enabled: matches!(
                    assignment,
                    FlagAssignment::Allowlisted | FlagAssignment::Rollout
                ),
                assignment,
            });
        }
        Ok(states)
    }
}

fn bucket(user_id: &str, key: &str) -> u16 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in user_id
        .bytes()
        .chain(std::iter::once(b':'))
        .chain(key.bytes())
    {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    (hash % 100) as u16
}

/// Creates or updates a flag after validation.
pub struct SetFeatureFlag<'a> {
    pub flags: &'a dyn FeatureFlagRepository,
}

impl SetFeatureFlag<'_> {
    pub fn execute(&self, flag: &FeatureFlag) -> Result<(), DomainError> {
        flag.validate()?;
        self.flags.save(flag)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[derive(Default)]
    struct Memory(Mutex<Vec<FeatureFlag>>);

    impl FeatureFlagRepository for Memory {
        fn all(&self) -> Vec<FeatureFlag> {
            self.0.lock().unwrap().clone()
        }

        fn get(&self, key: &str) -> Option<FeatureFlag> {
            self.all().into_iter().find(|flag| flag.key == key)
        }

        fn save(&self, flag: &FeatureFlag) -> Result<(), DomainError> {
            let mut flags = self.0.lock().unwrap();
            match flags.iter_mut().find(|existing| existing.key == flag.key) {
                Some(existing) => *existing = flag.clone(),
                None => flags.push(flag.clone()),
            }
            Ok(())
        }
    }

    fn flag(key: &str, enabled: bool, percent: u8, allowlist: &[&str]) -> FeatureFlag {
        FeatureFlag {
            key: key.into(),
            description: String::new(),
            enabled,
            rollout_percent: percent,
            allowlist: allowlist.iter().map(|value| (*value).to_string()).collect(),
        }
    }

    fn states(repo: &Memory, user: &str) -> Vec<FlagState> {
        EvaluateFlags { flags: repo }.execute(user).unwrap()
    }

    #[test]
    fn disabled_never_reaches_anyone() {
        let repo = Memory::default();
        repo.save(&flag("off", false, 100, &["tester-user"]))
            .unwrap();
        let result = states(&repo, "tester-user");
        assert_eq!(result[0].assignment, FlagAssignment::Disabled);
        assert!(!result[0].enabled);
    }

    #[test]
    fn allowlist_wins_over_rollout() {
        let repo = Memory::default();
        repo.save(&flag("beta", true, 0, &["tester-user"])).unwrap();
        let result = states(&repo, "tester-user");
        assert_eq!(result[0].assignment, FlagAssignment::Allowlisted);
        assert!(result[0].enabled);
        assert!(!states(&repo, "another-user")[0].enabled);
    }

    #[test]
    fn rollout_zero_and_hundred_are_absolute() {
        let repo = Memory::default();
        repo.save(&flag("none", true, 0, &[])).unwrap();
        repo.save(&flag("all", true, 100, &[])).unwrap();
        for user in ["user-0001", "user-0002", "user-0003"] {
            let result = states(&repo, user);
            let find = |key: &str| result.iter().find(|state| state.key == key).expect("flag");
            assert!(!find("none").enabled);
            assert!(find("all").enabled);
        }
    }

    #[test]
    fn assignment_is_deterministic_per_user() {
        let repo = Memory::default();
        repo.save(&flag("half", true, 50, &[])).unwrap();
        for user in ["user-0001", "user-0002", "user-0003", "user-0004"] {
            let first = states(&repo, user)[0].enabled;
            let second = states(&repo, user)[0].enabled;
            assert_eq!(first, second);
        }
    }

    #[test]
    fn rejects_short_user_ids_and_bad_flags() {
        let repo = Memory::default();
        repo.save(&flag("ok", true, 100, &[])).unwrap();
        assert!(EvaluateFlags { flags: &repo }.execute("short").is_err());
        let invalid = flag("Bad Key", true, 100, &[]);
        assert!(SetFeatureFlag { flags: &repo }.execute(&invalid).is_err());
    }
}
