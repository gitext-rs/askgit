# Design

The intended properties of this project and their motivations.

## Relationship to `git2`

The API structure should mirror `git2`'s where possible.
To make this easier to track, the filesystem organization of the API should mirror `git2`.
The API mirrors the modern parts of `git2` and omits deprecated items.
Where an item is superseded by an `_ext` variant, that variant should take the original name.

A function intended to mirror `git2` may start as a placeholder.
Each placeholder should be gated by `#[cfg(feature = "unstable-todo")]` and have a `todo!()` body.
A type from `git2` that is only used by `unstable-todo`-gated functions should also be gated by that feature.
Placeholders should omit details specific to the `git2` backend like handle lifetimes,
explicit trait impls (`Drop`, `Debug`, etc), and C bindings.
Rust containers should replace `git2` wrappers around C containers (e.g. `StringArray`).

Each non-placeholder function that mirrors a `git2` function should have differential tests.
Getters that expose stored state should be covered by assertions in tests for the operations that establish or change that state.
Each test should compare the outcome against `git2` under the same starting conditions.
Intentional differences in behavior should be explicit in the assertions.
Where practical, each test should also include a snapshot of the observable behavior.
Repo fixtures should be initialized with `git`.

## Relationship to `git`

Operations should generally be delegated to `git` to ensure availability of the latest behavioral features and avoid incidental breakages.
A performance-critical operation may be implemented in Rust when `git` clearly defines its behavior and the implementation requires little code.
Validation should be deferred to `git` unless checking earlier provides a concrete benefit to the caller.
The API should allow a Rust implementation to be replaced with a call to `git` without breaking callers.

Each function that invokes `git` is documented with the relevant minimum versions of `git` that affect its behavior.
A "required" version is the first version that supports a given call;
earlier versions return an error.
A "respected" version is the first version that exhibits a particular observable behavior;
the same call succeeds on earlier supported versions with different behavior.
