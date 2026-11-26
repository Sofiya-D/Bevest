# bevest
Project to test bevy

## To reduce compile time:
This is the most impactful compilation time decrease! You can compile bevy as dynamic library, preventing it from having to be statically linked each time you rebuild your project. You can enable this with the dynamic_linking feature flag.
```cargo run --features bevy/dynamic_linking```
If you don't want to add the --features bevy/dynamic_linking to each run, this flag can permanently be set with this command (edits Cargo.toml for you):
```cargo add bevy -F dynamic_linking```
