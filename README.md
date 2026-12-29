# v42-nshm

Native modules (`nshm`) for [NSH](https://github.com/longbridge/nsh) that live outside NSH core.

Each module is gated behind an opt-in Cargo feature (`default = []`) so apps only pay for the modules they turn on.

## Modules

| Feature | Rust | TypeScript (`"v42-nshm"`) | Platforms |
| --- | --- | --- | --- |
| `reduce-transparency` | `v42_nshm::reduce_transparency` | `ReduceTransparency` | macOS, iOS, Windows, Web (`false` on Linux / Android) |

## Usage

### TypeScript / TSX

Add the dependency to `nsh.json`:

```json
{
  "dependencies": {
    "v42-nshm": {
      "github": "vibe42-ai/v42-nshm",
      "tag": "v0.1.1",
      "features": ["reduce-transparency"]
    }
  }
}
```

Wrap `ReduceTransparency` in a reactive signal in your app:

```tsx
import { signal, View } from "nsh";
import { ReduceTransparency } from "v42-nshm";

const reduceTransparency = signal(ReduceTransparency.enabled());
ReduceTransparency.watch((enabled) => reduceTransparency.set(enabled));

export function Panel() {
  return (
    <View
      class={
        reduceTransparency()
          ? "bg-surface"
          : "bg-surface/70 backdrop-blur-xl"
      }
    />
  );
}
```

### Rust

```rust
let reduced = v42_nshm::reduce_transparency::enabled();
let _sub = v42_nshm::reduce_transparency::watch(|enabled| {
    // reacts live when the OS/browser accessibility setting changes
});
```

## Platform details (`reduce-transparency`)

- **macOS**: `NSWorkspace.sharedWorkspace.accessibilityDisplayShouldReduceTransparency` + `NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification`
- **iOS**: `UIAccessibilityIsReduceTransparencyEnabled()` + `UIAccessibilityReduceTransparencyStatusDidChangeNotification`
- **Windows**: one `Windows.UI.ViewManagement.UISettings` per UI thread reading `!AdvancedEffectsEnabled` + live `AdvancedEffectsEnabledChanged`
- **Web**: `window.matchMedia("(prefers-reduced-transparency: reduce)")` + `change` event
- **Linux / Android**: returns `false` (no corresponding system-wide reduce-transparency setting)

## License

MIT
