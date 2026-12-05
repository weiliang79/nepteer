# Dependencies and licenses

The complete resolved dependency metadata is recorded in [LICENSE_INVENTORY.md](LICENSE_INVENTORY.md). This is a first metadata review, not a claim that the complete application is MIT-compatible or ready for public distribution. No project-wide license has been selected. Review platform-specific bundled code, full license texts and notices before distribution; in particular review Windows optional packages from the CI inventory. No Steam Deck Tools source or assets are included.

## Direct dependencies and purpose

| Dependency                                                                | Reason                                                   | Declared license   |
| ------------------------------------------------------------------------- | -------------------------------------------------------- | ------------------ |
| React, react-dom                                                          | Dashboard, local navigation and settings                 | MIT                |
| @tauri-apps/api                                                           | Typed read-only invoke transport                         | MIT OR Apache-2.0  |
| class-variance-authority                                                  | shadcn Button variants                                   | Apache-2.0         |
| clsx, tailwind-merge                                                      | shadcn class composition                                 | MIT                |
| tauri                                                                     | Native window, webview and command transport             | MIT OR Apache-2.0  |
| tauri-build                                                               | Tauri config, command permissions, platform resources    | MIT OR Apache-2.0  |
| serde                                                                     | Rust JSON serialization                                  | MIT OR Apache-2.0  |
| ts-rs                                                                     | Generate TypeScript types from Rust DTOs                 | MIT                |
| serde_json                                                                | Rust serialization and IPC assertions in tests           | MIT OR Apache-2.0  |
| @tauri-apps/cli                                                           | Development, icons and native bundles                    | MIT OR Apache-2.0  |
| Vite, @vitejs/plugin-react                                                | Local frontend server and production compilation         | MIT                |
| Tailwind CSS, @tailwindcss/vite                                           | Styles and design tokens                                 | MIT                |
| TypeScript                                                                | Frontend type checking                                   | Apache-2.0         |
| @types/node, @types/react, @types/react-dom                               | Type declarations                                        | MIT                |
| ESLint, @eslint/js, typescript-eslint, eslint-plugin-react-hooks, globals | Static checks                                            | MIT                |
| Prettier                                                                  | Consistent formatting                                    | MIT                |
| Vitest                                                                    | Frontend test runner                                     | MIT                |
| jsdom                                                                     | Test-only DOM implementation                             | MIT                |
| @testing-library/react, jest-dom, user-event                              | Accessible UI behavior assertions                        | MIT                |
| pnpm                                                                      | Pinned workspace dependency manager                      | MIT                |
| shadcn/ui Button source                                                   | Small local accessible button; no Slot dependency needed | MIT (notice below) |

Rust's `tauri/test` feature is enabled only for development tests to verify actual command dispatch and permission boundaries using a mock runtime. The production feature set does not include it. Generated icons derive from the project-owned geometric SVG.

## Step 2 Windows dependencies

`windows-sys` 0.61.2 (MIT OR Apache-2.0) supplies official read-only `GetSystemPowerStatus` / `GetLastError` bindings. `wmi` 0.18.4 (MIT OR Apache-2.0) provides typed local COM/WMI query handling so the app avoids hand-written unsafe COM/VARIANT lifetime code. Its default chrono feature is disabled. The only additional locked transitive package is `futures` 0.3.34 (MIT OR Apache-2.0); its component crates and the `windows` bindings already existed in the Tauri graph. All are Windows-only dependencies and none adds a runtime service or subprocess. Version and declared-license metadata were reviewed from downloaded Cargo manifests and recorded in the inventory. No Steam Deck Tools source is used.

## Step 3 shortcut dependency

`tauri-plugin-global-shortcut` 2.4.1 and its `global-hotkey` 0.8.0 backend are Apache-2.0 OR MIT. The official plugin supplies platform registration/lifecycle without a frontend dependency or custom keyboard hook. Windows uses RegisterHotKey/UnregisterHotKey (including no-repeat); macOS uses Carbon hotkey registration. Added transitive declared licenses are recorded in LICENSE_INVENTORY.md, including MIT/Apache keyboard-types and Windows bindings, Apache-2.0 gethostname, and MIT/Apache/LLVM-exception/Zlib alternatives in Linux-only support. No copied source or SteamOS assets were introduced. Full distribution notices/platform review remain required; metadata review is not legal clearance.

## Transitive review and remaining obligations

The inventory contains MIT/Apache/BSD/ISC/Unlicense/0BSD/MIT-0/Zlib packages, Unicode-3.0 data, BlueOak-1.0.0 packages, CC-BY-4.0 `caniuse-lite` data, MPL-2.0 CSS tooling and Rust components, and Apache LLVM exceptions. Some Rust packages offer LGPL as an alternative to MIT/Apache; select and document permitted alternatives for the actual distribution rather than assuming all alternatives apply. Preserve conjunctive license requirements such as BSD AND MIT and Apache AND MIT. Slash-separated older metadata needs confirmation against upstream license texts.

In particular, confirm MPL file-level source/notice obligations for any shipped portions, CC-BY attribution for included data, Unicode notices, native WebView2/Windows SDK runtime terms and NSIS installer tooling notices. Many entries are build/test-only; determine what actually ships. The external system WebView2 runtime is required, not redistributed by this installer. The license commands generate inventories, not a compliance certification. CI records Windows and macOS package metadata for further review.

## shadcn/ui notice

The local Button is a simplified adaptation of [shadcn/ui](https://github.com/shadcn-ui/ui), using a native button without the optional polymorphic Slot API. Its utility class composition follows the same source-available component pattern. The upstream MIT notice is preserved in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

## Step 4 native HID review

No new crate, frontend dependency, copied protocol implementation or native redistributable is added. Existing windows-sys 0.61.2 remains MIT OR Apache-2.0; newly enabled binding features cover SetupAPI, HID, file I/O, threading and security types. Windows supplies the linked OS DLLs. No hidapi/libusb DLL or replacement driver is packaged. Dependency license metadata is unchanged apart from the local Nepteer version. See NEPTUNE_RESEARCH.md for the investigated hidapi/SDL references; neither source is bundled or translated. No Neptune report parser is implemented. Existing distribution-notice review remains required; this is not a project-wide license compatibility certification.

## Step 5A protocol references

No dependency/package/license inventory changes are needed. The candidate parser and
transition model are original Nepteer code informed by factual published SDL/Valve
protocol information, with no copied driver or mechanically translated source.
The reviewed revision, exact facts, verification limits and Zlib provenance are in
NEPTUNE_RESEARCH.md; upstream notices are retained in THIRD_PARTY_NOTICES.md.
No SDL library or feature/configuration implementation is shipped. Steam Deck Tools
was not consulted or reused. This does not complete the broader distribution audit.

## Step 6D.1A researched backend — no dependency adoption

The [focused clearance record](decisions/step-6d1a-pawnio-monitoring-clearance.md#9-workstream-e--component-rights) newly identifies pinned PawnPP interpreter headers as MPL-2.0, including its conditional secondary-license provisions. The PawnIO GPL device-interface exception remains distinct from embedded LGPL-2.1-or-later module duties. Exact official driver/installer corresponding-source and redistribution closure, and the signed embedded-module modification/replacement compliance model, remain unresolved. A future LHM change would retain MPL covered-file source/notice obligations. Private use, public CI prototype artifacts, independently obtained drivers and bundled components have different obligations; no researched component is adopted or cleared for public distribution. Current inventories remain unchanged.

## Step 6D.1B researched AMD APIs — no dependency adoption

The [AMD licensing record and complete research-level consumer ledger](decisions/step-6d1b-amd-monitoring-api-feasibility.md#10-workstream-a--complete-consumer-licensing) identify the exact official ADLX v2.0 Rust component's local MIT grant and all 16 source modules. This grant is substantive component permission with notice retention; it does not license unrelated SDK headers, newly generated declarations or proprietary runtime binaries. Relevant source/agreement bytes already matched Step 6B.7. Complete original-consumer obligations under root §§1.10/3/12/Schedule B and the independently installed runtime's applicable production terms remain unresolved. A wholly permissively licensed complete Nepteer consumer is not established. No AMD runtime redistribution is proposed.

μProf and Ryzen Monitoring SDK evaluation-license dispositions remain blocked for the intended production model, subject to the record's supplied-evidence and exact-package limitations. Separate third-party MIT/BSD notices do not license AMD's proprietary monitoring engine. No AMD agreement is accepted, gated package downloaded, restricted material published or component adopted. Existing application dependencies, lockfiles, inventories and overall license status remain unchanged.

## Step 6D.1C exact target licensing clarification

The [target runtime record](decisions/step-6d1c-adlx-target-runtime-clearance.md#19-exact-l1-consumer-and-installed-runtime-licensing) associates the supplied installed ADLX version strings 1.1.0.44/hash with independently matching Valve package bytes and driver 31.0.21020.1014, declared September 6, 2023. No standalone applicable runtime agreement was obtained from the bounded package inventory; current general AMD terms are not silently assigned to this older package. This is new provenance, not complete consumer clearance.

The explicit MIT grant for the pinned official Rust component remains established, including covered-code modification/distribution with notices. The proposed L1 distributes original code, an appropriately licensed restricted adapter and MIT declarations/notices, with no AMD runtime/driver/INF/catalog/installer or restricted SDK header/sample/generated binding. Root §§1.10/3/12, Schedule B, prior ABI/documentation review and exact independently installed-runtime usage obligations remain unresolved. The decision separates synthetic, private, public source, compiled artifact, physical and production stages; none is authorized beyond P0 research. No dependency, project license, agreement acceptance, upstream contact or legal commission is introduced.

## Step 6D.1D native CPU research clarification

The [native CPU thermal research ledger](decisions/step-6d1d-native-cpu-thermal-alternatives.md#16-component-licensing-and-distribution-ledger) separates PawnIOLib LGPL-2.1-or-later, driver GPL-2.0-or-later with device-interface exception, incorporated PawnPP MPL-2.0 and signed-module LGPL-2.1-or-later. Removing LHM removes its managed/MPL consumer footprint, not these underlying duties. Independent installation does not settle complete usage/combination or replacement/source obligations. No component is adopted or redistributed.

Inspected HardwareMonitorCpp v0.2.5 is PolyForm Noncommercial 1.0.0, unsuitable for unrestricted FOSS reuse; fps_monitor is AGPL-3.0; Sanshoku v0.7.0 is MIT at root but underlying/derived provenance remains separate; RyzenAdj v0.19.0 is LGPL-3.0 at root with separate Windows backend components. These are research references, not dependencies or blanket compliance clearance. The direct-consumer question and inherited PawnIO/ADLX inquiries remain unsent; no agreement is accepted and no project-wide license selected.

## Step 6E cooling research clarification

[Step 6E](decisions/step-6e-steam-deck-cooling-architecture.md#18-component-licensing-and-distribution-ledger) records candidate-specific rights without adoption. Valve Linux source is GPL-2.0-or-later; the official Jupiter service package declares MIT, while historical PID.py is separately GPL-3.0-or-later and current exact-source grant closure remains qualified. Steam Deck Tools and Handheld Companion target code have CC BY-NC-SA 4.0 restrictions and are factual architecture references only. PHAWX-ON original C is MIT; embedded official modules and independently installed PawnIO components retain separate LGPL/GPL/MPL obligations. No third-party implementation is copied.

A possible original UMDF/KMDF cooling driver would need its own WDK/input/runtime rights, trusted signed PnP package, legitimate publisher/distribution and servicing plan. User-mode execution does not waive package signing; independent PawnIO installation does not clear consumer rights, driver provenance or EC arbitration. Complete ledgers, stage limits and unresolved costs/rights are in the decision. No agreement is accepted, no project-wide license selected, and no upstream clarification is sent.

## Step 6F power/performance research clarification

The [Step 6F component and architecture ledger](decisions/step-6f-apu-power-control-architecture.md#15-architecture-and-licensing-comparison-a1a9) preserves separate PawnIOLib LGPL, restricted-driver GPL/device-interface exception, PawnPP MPL and signed-module LGPL obligations. RyzenAdj v0.19.0 remains LGPL-3.0 at root with separate file/backend provenance; a replacement backend does not erase derived-library source/relinking/replacement duties. No legacy WinRing0/InpOut adoption or implementation reuse occurs. SDT/HC remain restricted factual references; PHAWX-ON original MIT code does not relicense embedded modules or other upstream-derived components.

Official SteamOS Manager 26.4.1 source/package review establishes MIT original source with Collabora/Valve/Igalia notices; Linux kernel interfaces/implementation and transitive components retain separate terms. Windows OS policy API use avoids an additional hardware driver, not SDK/runtime terms or permissions. ADLX historical tuning inherits exact L1/installed-runtime clearance limits; no total-APU or complete consumer rights follow from an API name. No new dependency, binary distribution, agreement acceptance, upstream inquiry or project-wide license selection is made.
