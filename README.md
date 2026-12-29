# v42-nshm

Native modules (`nshm`) for [NSH](https://github.com/longbridge/nsh) that live outside NSH core.

Each module is gated behind an opt-in Cargo feature (`default = []`) so apps only pay for the modules they turn on.

## Modules

| Feature | Rust | TypeScript (`"v42-nshm"`) | Platforms |
| --- | --- | --- | --- |
| `pixel-fit` | `v42_nshm::pixel_fit` | none: turning the feature on is enough | Windows (macOS and iOS already draw text this way; no effect elsewhere) |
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

## Pixel fit (`pixel-fit`)

At 100% and 125% scaling, the tops of small letters fall between two rows of pixels and grayscale text on Windows looks soft. With this feature the text of the whole app, up to 18 pixels, ends on whole pixels as Core Text draws it on macOS: lowercase letters first, capitals where they are close, strokes as thick as before, widths and line breaks unchanged. Chinese, Japanese and Korean fonts keep their shapes. Text drawn with `fontSmoothing: "subpixel-antialiased"` follows ClearType instead.

It needs an `nsh-core` with `Registry::fit_glyphs_with`.

## Platform details (`reduce-transparency`)

- **macOS**: `NSWorkspace.sharedWorkspace.accessibilityDisplayShouldReduceTransparency` + `NSWorkspaceAccessibilityDisplayOptionsDidChangeNotification`
- **iOS**: `UIAccessibilityIsReduceTransparencyEnabled()` + `UIAccessibilityReduceTransparencyStatusDidChangeNotification`
- **Windows**: one `Windows.UI.ViewManagement.UISettings` per UI thread reading `!AdvancedEffectsEnabled` + live `AdvancedEffectsEnabledChanged`
- **Web**: `window.matchMedia("(prefers-reduced-transparency: reduce)")` + `change` event
- **Linux / Android**: returns `false` (no corresponding system-wide reduce-transparency setting)

## License

MIT
