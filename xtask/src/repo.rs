//! The tasks of this repository. Each CI step runs one of them.

use crate::{SELF_CHECK, Step, Task};

/// The tasks, in the order of `cargo xtask list`.
pub const TASKS: &[Task] = &[
    Task {
        name: "fmt",
        about: "Check the format of each crate.",
        steps: &[Step::Cargo(&["fmt", "--all", "--check"])],
    },
    Task {
        name: "clippy",
        about: "Lint each target with test-support, then with boxed-trait too, warnings denied.",
        steps: &[
            Step::Cargo(&[
                "clippy",
                "--locked",
                "--all-targets",
                "--features",
                "test-support",
                "--",
                "-D",
                "warnings",
            ]),
            Step::Cargo(&[
                "clippy",
                "--locked",
                "--all-targets",
                "--features",
                "boxed-trait,test-support",
                "--",
                "-D",
                "warnings",
            ]),
        ],
    },
    Task {
        name: "self-check",
        about: "Lint and test the xtask crate: the task table and the CI guards.",
        steps: SELF_CHECK,
    },
    Task {
        name: "test",
        about: "Run the tests with test-support, then with boxed-trait too.",
        steps: &[
            Step::Cargo(&["test", "--locked", "--features", "test-support"]),
            Step::Cargo(&["test", "--locked", "--features", "boxed-trait,test-support"]),
        ],
    },
    Task {
        name: "doc",
        about: "Build the API docs with warnings denied.",
        steps: &[Step::CargoEnv(
            &[("RUSTDOCFLAGS", "-D warnings")],
            &["doc", "--locked", "--no-deps", "--features", "test-support"],
        )],
    },
    Task {
        name: "msrv",
        about: "Check the crate on the MSRV toolchain (1.97.0).",
        steps: &[Step::Toolchain(
            "1.97.0",
            &["check", "--locked", "--features", "test-support"],
        )],
    },
    Task {
        name: "autumn-main",
        about: "Run the tests against autumn-web from git main. CI allows a failure.",
        steps: &[Step::Cargo(&[
            "test",
            "--features",
            "test-support",
            "--config",
            "patch.crates-io.autumn-web.git=\"https://github.com/autumn-foundation/autumn\"",
        ])],
    },
    Task {
        name: "coverage",
        about: "Run the tests with coverage (lcov.info). Fail under 85% of the lines.",
        steps: &[Step::Cargo(&[
            "llvm-cov",
            "--locked",
            "--features",
            "test-support",
            "--lcov",
            "--output-path",
            "lcov.info",
            "--fail-under-lines",
            "85",
        ])],
    },
    Task {
        name: "pre-commit",
        about: "Run fmt, clippy and test. The git hook runs this task.",
        steps: &[Step::Task("fmt"), Step::Task("clippy"), Step::Task("test")],
    },
];

/// The tasks of `cargo xtask ci`, in the order of the CI jobs.
pub const CI: &[&str] = &[
    "fmt",
    "clippy",
    "self-check",
    "test",
    "doc",
    "msrv",
    "coverage",
];

/// The tasks that only run locally. CI does not run them.
pub const LOCAL: &[&str] = &["pre-commit"];
