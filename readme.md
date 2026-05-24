# crumbs

attach a trail of context messages to errors via attribute macros.

### usage

```rust
use crumbs::*;

#[crumb]
fn load_config(path: &str) -> Result<Config> {
    let bytes = std::fs::read(path)
        .with_crumb(|| format!("reading {path}"))?;
    parse_config(&bytes)
}

#[root_crumb]
fn main() -> Result {
    load_config("app.toml")?;
    Ok(())
}
```

```
main failed: load config: reading app.toml: No such file or directory
```

`#[crumb]` attaches a message to errors. default is the function name with underscores replaced by spaces.

`#[root_crumb]` marks the frame where the trail ends.

### custom messages

format strings can reference function arguments:

```rust
#[crumb("loading config from {path}")]
fn load_config(path: &str) -> Result<Config> { ... }
```

### manual context

methods on the `WithCrumb` trait:

- `.crumb(msg)` / `.with_crumb(|| msg)`: attach a frame
- `.root_crumb(msg)` / `.with_root_crumb(|| msg)`: attach and mark as root

### fail!

```rust
if value < 0 {
    fail!("value must be non-negative, got {}", value);
}
```
