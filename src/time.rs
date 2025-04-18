use std::{ops::{self}, sync::OnceLock};

pub use core::time::Duration;

pub trait NowProvider: Sync {
    fn now(&self) -> Duration;
}

mod instant {

    use super::*;

    #[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
    pub struct Instant(pub Duration);

    static NOW_PROVIDER:OnceLock<&'static dyn NowProvider> = OnceLock::new();

    impl Instant {

        pub fn set_now_provider(np:&'static dyn NowProvider) {

            let Ok(_) = NOW_PROVIDER.set(np) else {
            panic!("NowProvider for Instant should only be set once");
            };
        }

        pub fn now() -> Self {

            let now = NOW_PROVIDER
                .get()
                .expect("NowProvider should be set before calling Instant::now()")
                .now();

            Self(now)
        }

        pub fn duration_since(&self, earlier: Instant) -> Duration {
            (self.0 - earlier.0).into()
        }

        pub fn saturating_duration_since(&self, earlier: Instant) -> Duration {
            self.duration_since(earlier)
        }
    }

    impl ops::Add<Duration> for Instant {
        type Output = Instant;

        fn add(self, rhs: Duration) -> Self::Output {
            Self(self.0 + rhs)
        }
    }

    impl ops::Sub<Instant> for Instant {
        type Output = Instant;

        fn sub(self, rhs: Instant) -> Self::Output {
            Self(self.0 - rhs.0)
        }
    }

}

#[cfg(feature="user-instant")]
pub use instant::Instant;

mod system_time {

    use super::*;

    #[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
    pub struct SystemTime(pub Duration);


    static NOW_PROVIDER:OnceLock<&'static dyn NowProvider> = OnceLock::new();

    impl SystemTime {

        pub fn set_now_provider(np:&'static dyn NowProvider) {

            let Ok(_) = NOW_PROVIDER.set(np) else {
            panic!("NowProvider for Instant should only be set once");
            };
        }

        pub fn now() -> Self {

            let now = NOW_PROVIDER
                .get()
                .expect("NowProvider should be set before calling Instant::now()")
                .now();

            Self(now)
        }

        pub fn duration_since(&self, earlier: Instant) -> Duration {
            (self.0 - earlier.0).into()
        }

        pub fn saturating_duration_since(&self, earlier: Instant) -> Duration {
            self.duration_since(earlier)
        }
    }

    impl ops::Add<Duration> for SystemTime {
        type Output = SystemTime;

        fn add(self, rhs: Duration) -> Self::Output {
            Self(self.0 + rhs)
        }
    }

    impl ops::Sub<SystemTime> for SystemTime {
        type Output = SystemTime;

        fn sub(self, rhs: SystemTime) -> Self::Output {
            Self(self.0 - rhs.0)
        }
    }
}

#[cfg(feature="user-system-time")]
pub use system_time::SystemTime;
