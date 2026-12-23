# Third-party notices · Mentions tierces

Atlas PC Monitor itself is released under the MIT License (see `LICENSE`). The executables and the Linux packages also
contain the software below, each under its own license. The license texts shipped by these projects are in
`licenses/THIRD-PARTY-LICENSES.txt`.

Atlas PC Monitor est publié sous licence MIT (voir `LICENSE`). Les exécutables et les paquets Linux contiennent aussi les
logiciels ci-dessous, chacun sous sa propre licence. Les textes de licence fournis par ces projets sont dans
`licenses/THIRD-PARTY-LICENSES.txt`.

## Fonts, AppImage and modified code · Polices, AppImage et code modifié

| Component · Composant | License · Licence |
| --- | --- |
| [Inter](https://rsms.me/inter/), [IBM Plex Mono](https://github.com/IBM/plex), [Space Grotesk](https://github.com/floriankarsten/space-grotesk) | SIL Open Font License 1.1 (`crates/core/assets/fonts/OFL-*.txt`) |
| [AppImage type2 runtime](https://github.com/AppImage/type2-runtime) (AppImage) | MIT; statically includes · contient libfuse (LGPL-2.1) and · et squashfuse (BSD-2-Clause) |
| [libxkbcommon](https://xkbcommon.org/), [libxcb](https://xcb.freedesktop.org/) (AppImage, Ubuntu 22.04 packages · paquets d'Ubuntu 22.04) | MIT |

`vendor/` holds four GPUI 0.3.0 crates (Apache-2.0), changed by a few lines so that they build with stable Rust.
`shaders/` holds the shaders of `gpui_renderer_d3d11` 0.3.0 (Apache-2.0), compiled for cross-building from Linux.

`vendor/` contient quatre composants de GPUI 0.3.0 (Apache-2.0), modifiés de quelques lignes pour compiler avec Rust stable.
`shaders/` contient les shaders de `gpui_renderer_d3d11` 0.3.0 (Apache-2.0), compilés pour la compilation croisée depuis Linux.

## Rust libraries · Bibliothèques Rust

Source code of each library · Code source de chaque bibliothèque : `https://crates.io/crates/<name>`.

| Package · Paquet | Version | License · Licence | System · Système |
| --- | --- | --- | --- |
| accesskit | 0.24.1 | MIT OR Apache-2.0 | Windows, Linux |
| accesskit_atspi_common | 0.19.1 | MIT OR Apache-2.0 | Linux |
| accesskit_consumer | 0.38.0 | MIT OR Apache-2.0 | Windows, Linux |
| accesskit_unix | 0.22.1 | MIT OR Apache-2.0 | Linux |
| accesskit_windows | 0.34.0 | MIT OR Apache-2.0 | Windows |
| addr2line | 0.27.1 | Apache-2.0 OR MIT | Linux |
| adler2 | 2.0.1 | 0BSD OR MIT OR Apache-2.0 | Windows, Linux |
| aes | 0.9.4 | MIT OR Apache-2.0 | Linux |
| ahash | 0.8.17 | MIT OR Apache-2.0 | Linux |
| aho-corasick | 1.1.5 | Unlicense OR MIT | Windows, Linux |
| aligned | 0.4.3 | MIT OR Apache-2.0 | Windows, Linux |
| aligned-vec | 0.6.4 | MIT | Windows, Linux |
| allocator-api2 | 0.2.22 | MIT OR Apache-2.0 | Windows, Linux |
| annotate-snippets | 0.12.18 | MIT OR Apache-2.0 | Windows, Linux |
| anstyle | 1.0.15 | MIT OR Apache-2.0 | Windows, Linux |
| anyhow | 1.0.105 | MIT OR Apache-2.0 | Windows, Linux |
| arc-swap | 1.9.5 | MIT OR Apache-2.0 | Windows, Linux |
| arg_enum_proc_macro | 0.3.4 | MIT | Windows, Linux |
| arraydeque | 0.5.1 | MIT/Apache-2.0 | Windows, Linux |
| arrayref | 0.3.9 | BSD-2-Clause | Windows, Linux |
| arrayvec | 0.7.9 | MIT OR Apache-2.0 | Windows, Linux |
| as-raw-xcb-connection | 1.0.1 | MIT OR Apache-2.0 | Linux |
| as-slice | 0.2.1 | MIT OR Apache-2.0 | Windows, Linux |
| ash | 0.38.0+1.3.281 | MIT OR Apache-2.0 | Linux |
| ashpd | 0.13.13 | MIT | Linux |
| ashpd | 0.14.3 | MIT | Linux |
| async-broadcast | 0.7.2 | MIT OR Apache-2.0 | Linux |
| async-channel | 2.5.0 | Apache-2.0 OR MIT | Windows, Linux |
| async-executor | 1.14.1 | Apache-2.0 OR MIT | Windows, Linux |
| async-fs | 2.3.0 | Apache-2.0 OR MIT | Windows, Linux |
| async-io | 2.7.0 | Apache-2.0 OR MIT | Windows, Linux |
| async-lock | 3.5.0 | Apache-2.0 OR MIT | Windows, Linux |
| async-net | 2.0.0 | Apache-2.0 OR MIT | Windows, Linux |
| async-process | 2.6.0 | Apache-2.0 OR MIT | Windows, Linux |
| async-recursion | 1.2.0 | MIT OR Apache-2.0 | Linux |
| async-signal | 0.2.15 | Apache-2.0 OR MIT | Linux |
| async-task | 4.8.0 | Apache-2.0 OR MIT | Windows, Linux |
| async-trait | 0.1.92 | MIT OR Apache-2.0 | Linux |
| atomic-waker | 1.1.2 | Apache-2.0 OR MIT | Windows, Linux |
| atspi | 0.29.0 | Apache-2.0 OR MIT | Linux |
| atspi-common | 0.13.0 | Apache-2.0 OR MIT | Linux |
| atspi-proxies | 0.13.0 | Apache-2.0 OR MIT | Linux |
| autocfg | 1.5.2 | Apache-2.0 OR MIT | Windows, Linux |
| av-scenechange | 0.14.1 | MIT | Windows, Linux |
| av1-grain | 0.2.5 | BSD-2-Clause | Windows, Linux |
| avif-serialize | 0.8.9 | BSD-3-Clause | Windows, Linux |
| aws-lc-rs | 1.20.0 | ISC AND (Apache-2.0 OR ISC) | Windows, Linux |
| aws-lc-sys | 0.48.0 | ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) | Windows, Linux |
| backtrace | 0.3.77 | MIT OR Apache-2.0 | Windows, Linux |
| base62 | 2.3.0 | MIT | Windows, Linux |
| base64 | 0.22.1 | MIT OR Apache-2.0 | Windows, Linux |
| base64 | 0.23.1 | MIT OR Apache-2.0 | Windows, Linux |
| base64ct | 1.8.3 | Apache-2.0 OR MIT | Windows, Linux |
| bit-set | 0.11.1 | Apache-2.0 OR MIT | Linux |
| bit-vec | 0.10.2 | Apache-2.0 OR MIT | Linux |
| bit_field | 0.10.4 | MIT OR Apache-2.0 | Windows, Linux |
| bitflags | 1.3.2 | MIT/Apache-2.0 | Windows, Linux |
| bitflags | 2.13.2 | MIT OR Apache-2.0 | Windows, Linux |
| bitstream-io | 4.10.0 | MIT/Apache-2.0 | Windows, Linux |
| block-buffer | 0.10.4 | MIT OR Apache-2.0 | Windows, Linux |
| block-buffer | 0.12.3 | MIT OR Apache-2.0 | Linux |
| block-padding | 0.4.2 | MIT OR Apache-2.0 | Linux |
| blocking | 1.7.0 | Apache-2.0 OR MIT | Windows, Linux |
| bstr | 1.14.0 | MIT OR Apache-2.0 | Windows, Linux |
| built | 0.8.1 | MIT | Windows, Linux |
| bumpalo | 3.20.4 | MIT OR Apache-2.0 | Windows, Linux |
| bytemuck | 1.25.2 | Zlib OR Apache-2.0 OR MIT | Windows, Linux |
| bytemuck_derive | 1.12.1 | Zlib OR Apache-2.0 OR MIT | Windows, Linux |
| byteorder | 1.5.1 | Unlicense OR MIT | Windows, Linux |
| byteorder-lite | 0.1.0 | Unlicense OR MIT | Windows, Linux |
| bytes | 1.12.2 | MIT | Windows, Linux |
| calloop | 0.14.5 | MIT | Linux |
| calloop-wayland-source | 0.4.2 | MIT | Linux |
| cbc | 0.2.1 | MIT OR Apache-2.0 | Linux |
| cc | 1.15.0 | MIT OR Apache-2.0 | Windows, Linux |
| cfg-if | 1.0.5 | MIT OR Apache-2.0 | Windows, Linux |
| cfg_aliases | 0.2.2 | MIT | Linux |
| chrono | 0.4.46 | MIT OR Apache-2.0 | Windows, Linux |
| cipher | 0.5.3 | MIT OR Apache-2.0 | Linux |
| cmake | 0.1.58 | MIT OR Apache-2.0 | Windows, Linux |
| cmov | 0.5.4 | Apache-2.0 OR MIT | Linux |
| codespan-reporting | 0.13.1 | Apache-2.0 | Linux |
| color_quant | 1.1.0 | MIT | Windows, Linux |
| concurrent-queue | 2.5.0 | Apache-2.0 OR MIT | Windows, Linux |
| const-oid | 0.10.3 | Apache-2.0 OR MIT | Linux |
| const-random | 0.1.20 | MIT OR Apache-2.0 | Linux |
| const-random-macro | 0.1.18 | MIT OR Apache-2.0 | Linux |
| convert_case | 0.10.0 | MIT | Windows, Linux |
| core_detect | 1.0.0 | MIT/Apache-2.0 | Windows, Linux |
| core_maths | 0.1.1 | MIT | Windows, Linux |
| cosmic-text | 0.19.0 | MIT OR Apache-2.0 | Linux |
| cpubits | 0.1.1 | MIT OR Apache-2.0 | Linux |
| cpufeatures | 0.2.17 | MIT OR Apache-2.0 | Windows, Linux |
| cpufeatures | 0.3.2 | MIT OR Apache-2.0 | Linux |
| crc32fast | 1.5.6 | MIT OR Apache-2.0 | Windows, Linux |
| crossbeam-deque | 0.8.8 | MIT OR Apache-2.0 | Windows, Linux |
| crossbeam-epoch | 0.9.21 | MIT OR Apache-2.0 | Windows, Linux |
| crossbeam-utils | 0.8.23 | MIT OR Apache-2.0 | Windows, Linux |
| crunchy | 0.2.4 | MIT | Linux |
| crypto-common | 0.1.7 | MIT OR Apache-2.0 | Windows, Linux |
| crypto-common | 0.2.2 | MIT OR Apache-2.0 | Linux |
| ctutils | 0.4.9 | Apache-2.0 OR MIT | Linux |
| data-url | 0.3.2 | MIT OR Apache-2.0 | Windows, Linux |
| der | 0.8.3 | Apache-2.0 OR MIT | Windows, Linux |
| derive_more | 2.1.1 | MIT | Windows, Linux |
| derive_more-impl | 2.1.1 | MIT | Windows, Linux |
| digest | 0.10.7 | MIT OR Apache-2.0 | Windows, Linux |
| digest | 0.11.3 | MIT OR Apache-2.0 | Linux |
| dirs | 6.0.0 | MIT OR Apache-2.0 | Linux |
| dirs-sys | 0.5.0 | MIT OR Apache-2.0 | Linux |
| displaydoc | 0.2.7 | MIT OR Apache-2.0 | Windows, Linux |
| dlib | 0.5.3 | MIT | Linux |
| document-features | 0.2.12 | MIT OR Apache-2.0 | Linux |
| downcast-rs | 1.2.1 | MIT/Apache-2.0 | Linux |
| dunce | 1.0.5 | CC0-1.0 OR MIT-0 OR Apache-2.0 | Windows, Linux |
| dyn-clone | 1.0.20 | MIT OR Apache-2.0 | Windows, Linux |
| either | 1.19.0 | MIT OR Apache-2.0 | Windows, Linux |
| embed-resource | 3.0.12 | MIT | Windows, Linux |
| encoding_rs | 0.8.44 | (Apache-2.0 OR MIT) AND BSD-3-Clause | Windows, Linux |
| encoding_rs_io | 0.1.8 | MIT OR Apache-2.0 | Windows, Linux |
| endi | 1.1.1 | MIT | Linux |
| enum-iterator | 2.3.0 | 0BSD | Windows, Linux |
| enum-iterator-derive | 1.5.0 | 0BSD | Windows, Linux |
| enumflags2 | 0.7.12 | MIT OR Apache-2.0 | Linux |
| enumflags2_derive | 0.7.12 | MIT OR Apache-2.0 | Linux |
| enumn | 0.1.14 | MIT OR Apache-2.0 | Windows, Linux |
| equator | 0.4.2 | MIT | Windows, Linux |
| equator-macro | 0.4.2 | MIT | Windows, Linux |
| equivalent | 1.0.3 | Apache-2.0 OR MIT | Windows, Linux |
| errno | 0.3.15 | MIT OR Apache-2.0 | Windows, Linux |
| etagere | 0.2.15 | MIT/Apache-2.0 | Windows, Linux |
| euclid | 0.22.14 | MIT OR Apache-2.0 | Windows, Linux |
| event-listener | 5.4.2 | Apache-2.0 OR MIT | Windows, Linux |
| event-listener-strategy | 0.5.4 | Apache-2.0 OR MIT | Windows, Linux |
| exr | 1.74.3 | BSD-3-Clause | Windows, Linux |
| fastrand | 2.5.0 | Apache-2.0 OR MIT | Windows, Linux |
| fax | 0.2.7 | MIT | Windows, Linux |
| fdeflate | 0.3.7 | MIT OR Apache-2.0 | Windows, Linux |
| filedescriptor | 0.8.3 | MIT | Linux |
| find-msvc-tools | 0.1.18 | MIT OR Apache-2.0 | Windows, Linux |
| flate2 | 1.1.11 | MIT OR Apache-2.0 | Windows, Linux |
| float-cmp | 0.9.0 | MIT | Windows, Linux |
| float-ord | 0.3.2 | MIT / Apache-2.0 | Linux |
| fluent-uri | 0.1.4 | MIT | Windows, Linux |
| flume | 0.12.0 | Apache-2.0/MIT | Windows, Linux |
| foldhash | 0.2.0 | Zlib | Windows, Linux |
| font-types | 0.11.3 | MIT OR Apache-2.0 | Windows, Linux |
| font-types | 0.12.7 | MIT OR Apache-2.0 | Windows, Linux |
| fontconfig-parser | 0.5.9 | MIT | Linux |
| fontdb | 0.23.0 | MIT | Linux |
| fontdb | 0.24.0 | MIT | Windows, Linux |
| foreign-types | 0.3.2 | MIT/Apache-2.0 | Linux |
| foreign-types-shared | 0.1.1 | MIT/Apache-2.0 | Linux |
| form_urlencoded | 1.2.3 | MIT OR Apache-2.0 | Windows, Linux |
| freetype-sys | 0.20.1 | MIT | Linux |
| futf | 0.1.5 | MIT / Apache-2.0 | Windows, Linux |
| futures | 0.3.34 | MIT OR Apache-2.0 | Windows, Linux |
| futures-channel | 0.3.34 | MIT OR Apache-2.0 | Windows, Linux |
| futures-core | 0.3.34 | MIT OR Apache-2.0 | Windows, Linux |
| futures-executor | 0.3.34 | MIT OR Apache-2.0 | Windows, Linux |
| futures-io | 0.3.34 | MIT OR Apache-2.0 | Windows, Linux |
| futures-lite | 2.7.0 | Apache-2.0 OR MIT | Windows, Linux |
| futures-macro | 0.3.34 | MIT OR Apache-2.0 | Windows, Linux |
| futures-sink | 0.3.34 | MIT OR Apache-2.0 | Windows, Linux |
| futures-task | 0.3.34 | MIT OR Apache-2.0 | Windows, Linux |
| futures-util | 0.3.34 | MIT OR Apache-2.0 | Windows, Linux |
| generic-array | 0.14.7 | MIT | Windows, Linux |
| gethostname | 1.1.0 | Apache-2.0 | Windows, Linux |
| getrandom | 0.2.17 | MIT OR Apache-2.0 | Windows, Linux |
| getrandom | 0.3.4 | MIT OR Apache-2.0 | Windows, Linux |
| getrandom | 0.4.4 | MIT OR Apache-2.0 | Windows, Linux |
| gif | 0.14.2 | MIT OR Apache-2.0 | Windows, Linux |
| gimli | 0.34.1 | MIT OR Apache-2.0 | Linux |
| glob | 0.3.4 | MIT OR Apache-2.0 | Windows, Linux |
| globset | 0.4.22 | Unlicense OR MIT | Windows, Linux |
| globwalk | 0.8.1 | MIT | Windows, Linux |
| glow | 0.18.0 | MIT OR Apache-2.0 OR Zlib | Linux |
| gpu-allocator | 0.28.0 | MIT OR Apache-2.0 | Linux |
| gpui | 0.3.0 | Apache-2.0 | Windows, Linux |
| gpui-base | 1.1.0 | Apache-2.0 | Windows, Linux |
| gpui-component | 1.1.0 | Apache-2.0 | Windows, Linux |
| gpui-component-macros | 1.1.0 | Apache-2.0 | Windows, Linux |
| gpui-kit-assets | 1.1.0 | Apache-2.0 | Windows, Linux |
| gpui-macros | 0.3.0 | Apache-2.0 | Windows, Linux |
| gpui-pre-macros | 0.3.16 | Apache-2.0 | Windows, Linux |
| gpui_derive_refineable | 0.3.0 | Apache-2.0 | Windows, Linux |
| gpui_http_client | 0.3.0 | Apache-2.0 | Windows, Linux |
| gpui_platform | 0.3.0 | Apache-2.0 | Windows, Linux |
| gpui_platform_linux | 0.3.0 | Apache-2.0 | Linux |
| gpui_platform_windows | 0.3.0 | Apache-2.0 | Windows |
| gpui_refineable | 0.3.0 | Apache-2.0 | Windows, Linux |
| gpui_renderer_d3d11 | 0.3.0 | Apache-2.0 | Windows |
| gpui_renderer_wgpu | 0.3.0 | Apache-2.0 | Linux |
| gpui_scheduler | 0.3.0 | Apache-2.0 | Windows, Linux |
| gpui_shared_string | 0.3.0 | Apache-2.0 | Windows, Linux |
| gpui_sum_tree | 0.3.0 | Apache-2.0 | Windows, Linux |
| gpui_util | 0.3.0 | Apache-2.0 | Windows, Linux |
| granit-parser | 1.3.0 | MIT OR Apache-2.0 | Windows, Linux |
| half | 2.7.1 | MIT OR Apache-2.0 | Windows, Linux |
| harfrust | 0.12.0 | MIT | Windows, Linux |
| harfrust | 0.5.2 | MIT | Linux |
| hash32 | 0.3.1 | MIT OR Apache-2.0 | Windows, Linux |
| hashbrown | 0.14.5 | MIT OR Apache-2.0 | Linux |
| hashbrown | 0.16.1 | MIT OR Apache-2.0 | Windows, Linux |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 | Windows, Linux |
| heapless | 0.9.4 | MIT OR Apache-2.0 | Windows, Linux |
| heck | 0.5.0 | MIT OR Apache-2.0 | Windows, Linux |
| hex | 0.4.3 | MIT OR Apache-2.0 | Linux |
| hkdf | 0.13.0 | MIT OR Apache-2.0 | Linux |
| hmac | 0.13.0 | MIT OR Apache-2.0 | Linux |
| html5ever | 0.27.0 | MIT OR Apache-2.0 | Windows, Linux |
| http | 1.6.0 | MIT OR Apache-2.0 | Windows, Linux |
| http-body | 1.1.0 | MIT | Windows, Linux |
| httparse | 1.10.1 | MIT OR Apache-2.0 | Windows, Linux |
| hybrid-array | 0.4.16 | MIT OR Apache-2.0 | Linux |
| iana-time-zone | 0.1.65 | MIT OR Apache-2.0 | Linux |
| icu_collections | 2.4.0 | Unicode-3.0 | Windows, Linux |
| icu_locale_core | 2.4.0 | Unicode-3.0 | Windows, Linux |
| icu_locale_fallback | 2.4.0 | Unicode-3.0 | Windows, Linux |
| icu_locale_fallback_data | 2.4.0 | Unicode-3.0 | Windows, Linux |
| icu_normalizer | 2.4.0 | Unicode-3.0 | Windows, Linux |
| icu_normalizer_data | 2.4.0 | Unicode-3.0 | Windows, Linux |
| icu_properties | 2.4.0 | Unicode-3.0 | Windows, Linux |
| icu_properties_data | 2.4.0 | Unicode-3.0 | Windows, Linux |
| icu_provider | 2.4.0 | Unicode-3.0 | Windows, Linux |
| icu_segmenter | 2.4.0 | Unicode-3.0 | Windows, Linux |
| icu_segmenter_data | 2.4.0 | Unicode-3.0 | Windows, Linux |
| idna | 1.1.0 | MIT OR Apache-2.0 | Windows, Linux |
| idna_adapter | 1.2.2 | Apache-2.0 OR MIT | Windows, Linux |
| ignore | 0.4.35 | Unlicense OR MIT | Windows, Linux |
| image | 0.25.10 | MIT OR Apache-2.0 | Windows, Linux |
| image-webp | 0.2.5 | MIT OR Apache-2.0 | Windows, Linux |
| imagesize | 0.14.0 | MIT | Windows, Linux |
| imagesize | 0.15.0 | MIT | Windows, Linux |
| imgref | 1.12.3 | CC0-1.0 OR Apache-2.0 | Windows, Linux |
| indexmap | 2.15.0 | Apache-2.0 OR MIT | Windows, Linux |
| inotify | 0.11.5 | ISC | Linux |
| inotify-sys | 0.1.8 | ISC | Linux |
| inout | 0.2.6 | MIT OR Apache-2.0 | Linux |
| inventory | 0.3.27 | MIT OR Apache-2.0 | Windows, Linux |
| is-docker | 0.2.0 | MIT | Linux |
| is-wsl | 0.4.0 | MIT | Linux |
| itertools | 0.11.0 | MIT OR Apache-2.0 | Windows, Linux |
| itertools | 0.14.0 | MIT OR Apache-2.0 | Windows, Linux |
| itoa | 1.0.19 | MIT OR Apache-2.0 | Windows, Linux |
| jiff | 0.2.46 | Unlicense OR MIT | Windows, Linux |
| jiff | 1.1.1 | Unlicense OR MIT | Windows, Linux |
| jiff-core | 0.1.8 | Unlicense OR MIT | Windows, Linux |
| jiff-core | 1.1.1 | Unlicense OR MIT | Windows, Linux |
| jiff-static | 0.2.46 | Unlicense OR MIT | Windows, Linux |
| jiff-static | 1.1.1 | Unlicense OR MIT | Windows, Linux |
| jiff-tzdb | 0.1.10 | Unlicense OR MIT | Windows |
| jiff-tzdb | 1.0.0 | Unlicense OR MIT | Windows |
| jiff-tzdb-platform | 0.1.3 | Unlicense OR MIT | Windows |
| jiff-tzdb-platform | 1.0.0 | Unlicense OR MIT | Windows |
| jobserver | 0.1.36 | MIT OR Apache-2.0 | Windows, Linux |
| khronos-egl | 6.0.0 | MIT/Apache-2.0 | Linux |
| krilla | 0.8.2 | MIT OR Apache-2.0 | Windows, Linux |
| kurbo | 0.13.2 | Apache-2.0 OR MIT | Windows, Linux |
| lazy_static | 1.5.1 | MIT OR Apache-2.0 | Linux |
| lebe | 0.5.3 | BSD-3-Clause | Windows, Linux |
| libc | 0.2.192 | MIT OR Apache-2.0 | Windows, Linux |
| libloading | 0.8.9 | ISC | Linux |
| libm | 0.2.16 | MIT | Windows, Linux |
| linebender_resource_handle | 0.1.1 | Apache-2.0 OR MIT | Linux |
| linux-raw-sys | 0.12.1 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Linux |
| litemap | 0.8.3 | Unicode-3.0 | Windows, Linux |
| litrs | 1.1.0 | MIT OR Apache-2.0 | Linux |
| lock_api | 0.4.14 | MIT OR Apache-2.0 | Windows, Linux |
| log | 0.4.35 | MIT OR Apache-2.0 | Windows, Linux |
| loop9 | 0.1.5 | MIT | Windows, Linux |
| lsp-types | 0.97.0 | MIT | Windows, Linux |
| lyon_geom | 1.0.20 | MIT OR Apache-2.0 | Windows, Linux |
| lyon_path | 1.0.19 | MIT OR Apache-2.0 | Windows, Linux |
| mac | 0.1.1 | MIT/Apache-2.0 | Windows, Linux |
| macro_rules_attribute | 0.2.3 | Apache-2.0 OR MIT OR Zlib | Linux |
| macro_rules_attribute-proc_macro | 0.2.3 | Apache-2.0 OR MIT OR Zlib | Linux |
| markdown | 1.0.0 | MIT | Windows, Linux |
| markup5ever | 0.12.1 | MIT OR Apache-2.0 | Windows, Linux |
| markup5ever_rcdom | 0.3.0 | MIT OR Apache-2.0 | Windows, Linux |
| maybe-rayon | 0.1.1 | MIT | Windows, Linux |
| md-5 | 0.11.0 | MIT OR Apache-2.0 | Linux |
| memchr | 2.8.4 | Unlicense OR MIT | Windows, Linux |
| memmap2 | 0.9.12 | MIT OR Apache-2.0 | Windows, Linux |
| miniz_oxide | 0.8.9 | MIT OR Zlib OR Apache-2.0 | Windows, Linux |
| miniz_oxide | 0.9.1 | MIT OR Zlib OR Apache-2.0 | Windows, Linux |
| mio | 1.2.6 | MIT | Linux |
| moxcms | 0.8.2 | BSD-3-Clause OR Apache-2.0 | Windows, Linux |
| multiversion | 0.8.1 | MIT OR Apache-2.0 | Windows, Linux |
| multiversion-macros | 0.8.1 | MIT OR Apache-2.0 | Windows, Linux |
| multiversion_no_op | 1.0.0 | Apache-2.0 OR MIT | Windows, Linux |
| naga | 31.0.1 | MIT OR Apache-2.0 | Linux |
| naga-types | 31.0.1 | MIT OR Apache-2.0 | Linux |
| native-tls | 0.2.18 | MIT OR Apache-2.0 | Windows, Linux |
| new_debug_unreachable | 1.0.6 | MIT | Windows, Linux |
| no_std_io2 | 0.9.4 | Apache-2.0 OR MIT | Windows, Linux |
| nohash-hasher | 0.2.0 | Apache-2.0 OR MIT | Windows, Linux |
| nom | 8.0.0 | MIT | Windows, Linux |
| noop_proc_macro | 0.3.0 | MIT | Windows, Linux |
| normpath | 1.5.2 | MIT OR Apache-2.0 | Windows, Linux |
| notify | 9.0.1 | CC0-1.0 | Windows, Linux |
| notify-rust | 4.19.1 | MIT OR Apache-2.0 | Linux |
| notify-types | 2.3.1 | MIT OR Apache-2.0 | Windows, Linux |
| ntapi | 0.4.3 | Apache-2.0 OR MIT | Windows |
| num | 0.4.3 | MIT OR Apache-2.0 | Linux |
| num-bigint | 0.4.8 | MIT OR Apache-2.0 | Windows, Linux |
| num-bigint-dig | 0.9.1 | MIT/Apache-2.0 | Linux |
| num-complex | 0.4.6 | MIT OR Apache-2.0 | Linux |
| num-derive | 0.4.2 | MIT OR Apache-2.0 | Windows, Linux |
| num-integer | 0.1.47 | MIT OR Apache-2.0 | Windows, Linux |
| num-iter | 0.1.46 | MIT OR Apache-2.0 | Linux |
| num-rational | 0.4.2 | MIT OR Apache-2.0 | Windows, Linux |
| num-traits | 0.2.19 | MIT OR Apache-2.0 | Windows, Linux |
| num_cpus | 1.17.0 | MIT OR Apache-2.0 | Windows, Linux |
| object | 0.40.0 | Apache-2.0 OR MIT | Linux |
| once_cell | 1.21.4 | MIT OR Apache-2.0 | Windows, Linux |
| oo7 | 0.7.3 | MIT | Linux |
| open | 5.4.5 | MIT | Windows, Linux |
| openssl | 0.10.83 | Apache-2.0 | Linux |
| openssl-macros | 0.1.2 | MIT OR Apache-2.0 | Linux |
| openssl-probe | 0.2.2 | MIT OR Apache-2.0 | Linux |
| openssl-sys | 0.9.119 | MIT | Linux |
| option-ext | 0.2.0 | MPL-2.0 | Linux |
| ordered-float | 5.5.1 | MIT | Linux |
| ordered-stream | 0.2.1 | MIT OR Apache-2.0 | Linux |
| parking | 2.2.1 | Apache-2.0 OR MIT | Windows, Linux |
| parking_lot | 0.12.5 | MIT OR Apache-2.0 | Windows, Linux |
| parking_lot_core | 0.9.12 | MIT OR Apache-2.0 | Windows, Linux |
| paste | 1.0.15 | MIT OR Apache-2.0 | Windows, Linux |
| pastey | 0.1.1 | MIT OR Apache-2.0 | Windows, Linux |
| pastey | 0.2.3 | MIT OR Apache-2.0 | Linux |
| pathfinder_geometry | 0.5.1 | MIT/Apache-2.0 | Linux |
| pathfinder_simd | 0.5.7 | MIT OR Apache-2.0 | Linux |
| pbkdf2 | 0.13.0 | MIT OR Apache-2.0 | Linux |
| pdf-writer | 0.15.0 | MIT OR Apache-2.0 | Windows, Linux |
| pem-rfc7468 | 1.0.0 | Apache-2.0 OR MIT | Windows, Linux |
| percent-encoding | 2.3.2 | MIT OR Apache-2.0 | Windows, Linux |
| phf | 0.11.3 | MIT | Windows, Linux |
| phf | 0.13.1 | MIT | Linux |
| phf_codegen | 0.11.3 | MIT | Windows, Linux |
| phf_generator | 0.11.3 | MIT | Windows, Linux |
| phf_generator | 0.13.1 | MIT | Linux |
| phf_macros | 0.13.1 | MIT | Linux |
| phf_shared | 0.11.3 | MIT | Windows, Linux |
| phf_shared | 0.13.1 | MIT | Linux |
| pico-args | 0.5.0 | MIT | Windows, Linux |
| pin-project | 1.2.0 | Apache-2.0 OR MIT | Windows, Linux |
| pin-project-internal | 1.2.0 | Apache-2.0 OR MIT | Windows, Linux |
| pin-project-lite | 0.2.19 | Apache-2.0 OR MIT | Windows, Linux |
| piper | 0.2.5 | MIT OR Apache-2.0 | Windows, Linux |
| pkg-config | 0.3.34 | MIT OR Apache-2.0 | Linux |
| png | 0.18.1 | MIT OR Apache-2.0 | Windows, Linux |
| polling | 3.12.0 | Apache-2.0 OR MIT | Windows, Linux |
| pollster | 0.4.0 | Apache-2.0/MIT | Windows, Linux |
| polycool | 0.4.0 | MIT OR Apache-2.0 | Windows, Linux |
| potential_utf | 0.1.6 | Unicode-3.0 | Windows, Linux |
| ppv-lite86 | 0.2.21 | MIT OR Apache-2.0 | Windows, Linux |
| precomputed-hash | 0.1.1 | MIT | Windows, Linux |
| presser | 0.3.1 | MIT OR Apache-2.0 | Linux |
| proc-macro-crate | 3.5.0 | MIT OR Apache-2.0 | Windows, Linux |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 | Windows, Linux |
| profiling | 1.0.18 | MIT OR Apache-2.0 | Windows, Linux |
| profiling-procmacros | 1.0.18 | MIT OR Apache-2.0 | Windows, Linux |
| pxfm | 0.2.2 | BSD-3-Clause OR Apache-2.0 | Windows, Linux |
| qoi | 0.4.1 | MIT/Apache-2.0 | Windows, Linux |
| quick-error | 2.0.1 | MIT/Apache-2.0 | Windows, Linux |
| quick-xml | 0.41.0 | MIT | Linux |
| quote | 1.0.47 | MIT OR Apache-2.0 | Windows, Linux |
| rand | 0.8.8 | MIT OR Apache-2.0 | Windows, Linux |
| rand | 0.9.5 | MIT OR Apache-2.0 | Windows, Linux |
| rand_chacha | 0.3.1 | MIT OR Apache-2.0 | Windows, Linux |
| rand_chacha | 0.9.0 | MIT OR Apache-2.0 | Windows, Linux |
| rand_core | 0.6.4 | MIT OR Apache-2.0 | Windows, Linux |
| rand_core | 0.9.5 | MIT OR Apache-2.0 | Windows, Linux |
| rangemap | 1.10.0 | MIT/Apache-2.0 | Linux |
| rav1e | 0.8.1 | BSD-2-Clause | Windows, Linux |
| ravif | 0.13.0 | BSD-3-Clause | Windows, Linux |
| raw-window-handle | 0.6.2 | MIT OR Apache-2.0 OR Zlib | Windows, Linux |
| rayon | 1.12.0 | MIT OR Apache-2.0 | Windows, Linux |
| rayon-core | 1.13.0 | MIT OR Apache-2.0 | Windows, Linux |
| read-fonts | 0.37.0 | MIT OR Apache-2.0 | Linux |
| read-fonts | 0.39.2 | MIT OR Apache-2.0 | Windows, Linux |
| read-fonts | 0.41.0 | MIT OR Apache-2.0 | Windows, Linux |
| ref-cast | 1.0.27 | MIT OR Apache-2.0 | Windows, Linux |
| ref-cast-impl | 1.0.27 | MIT OR Apache-2.0 | Windows, Linux |
| regex | 1.13.2 | MIT OR Apache-2.0 | Windows, Linux |
| regex-automata | 0.4.19 | MIT OR Apache-2.0 | Windows, Linux |
| regex-syntax | 0.8.12 | MIT OR Apache-2.0 | Windows, Linux |
| renderdoc-sys | 1.1.0 | MIT OR Apache-2.0 | Linux |
| resvg | 0.49.0 | Apache-2.0 OR MIT | Windows, Linux |
| rfd | 0.17.2 | MIT | Windows, Linux |
| rgb | 0.8.53 | MIT | Windows, Linux |
| ring | 0.17.14 | Apache-2.0 AND ISC | Windows, Linux |
| ropey | 2.0.0-beta.1 | MIT OR Apache-2.0 | Windows, Linux |
| roxmltree | 0.21.3 | MIT OR Apache-2.0 | Windows, Linux |
| rust-i18n | 4.2.4 | MIT | Windows, Linux |
| rust-i18n-macro | 4.2.4 | MIT | Windows, Linux |
| rust-i18n-support | 4.2.4 | MIT | Windows, Linux |
| rustc-demangle | 0.1.28 | MIT/Apache-2.0 | Windows, Linux |
| rustc-hash | 1.1.0 | Apache-2.0/MIT | Linux |
| rustc-hash | 2.1.5 | Apache-2.0 OR MIT | Windows, Linux |
| rustc_version | 0.4.1 | MIT OR Apache-2.0 | Windows, Linux |
| rustix | 1.1.7 | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | Windows, Linux |
| rustls | 0.23.49 | Apache-2.0 OR ISC OR MIT | Windows, Linux |
| rustls-native-certs | 0.8.5 | Apache-2.0 OR ISC OR MIT | Linux |
| rustls-pki-types | 1.16.0 | MIT OR Apache-2.0 | Windows, Linux |
| rustls-platform-verifier | 0.7.1 | MIT OR Apache-2.0 | Windows, Linux |
| rustls-webpki | 0.103.17 | ISC | Windows, Linux |
| rustversion | 1.0.23 | MIT OR Apache-2.0 | Windows, Linux |
| rustybuzz | 0.20.1 | MIT | Windows, Linux |
| ryu | 1.0.23 | Apache-2.0 OR BSL-1.0 | Windows, Linux |
| same-file | 1.0.6 | Unlicense/MIT | Windows, Linux |
| schannel | 0.1.31 | MIT | Windows |
| schemars | 1.2.3 | MIT | Windows, Linux |
| schemars_derive | 1.2.3 | MIT | Windows, Linux |
| scoped-tls | 1.0.1 | MIT/Apache-2.0 | Linux |
| scopeguard | 1.2.0 | MIT OR Apache-2.0 | Windows, Linux |
| seahash | 4.1.0 | MIT | Windows, Linux |
| self_cell | 1.3.0 | Apache-2.0 OR GPL-2.0-only | Linux |
| semver | 1.0.28 | MIT OR Apache-2.0 | Windows, Linux |
| serde | 1.0.230 | MIT OR Apache-2.0 | Windows, Linux |
| serde-saphyr | 1.3.0 | MIT OR Apache-2.0 | Windows, Linux |
| serde_bytes | 0.11.19 | MIT OR Apache-2.0 | Linux |
| serde_core | 1.0.230 | MIT OR Apache-2.0 | Windows, Linux |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 | Windows, Linux |
| serde_derive_internals | 0.30.0 | MIT OR Apache-2.0 | Windows, Linux |
| serde_json | 1.0.157 | MIT OR Apache-2.0 | Windows, Linux |
| serde_repr | 0.1.21 | MIT OR Apache-2.0 | Windows, Linux |
| serde_spanned | 0.6.9 | MIT OR Apache-2.0 | Windows, Linux |
| serde_spanned | 1.1.3 | MIT OR Apache-2.0 | Windows, Linux |
| serde_urlencoded | 0.7.1 | MIT/Apache-2.0 | Windows, Linux |
| sha1_smol | 1.0.1 | BSD-3-Clause | Windows, Linux |
| sha2 | 0.10.9 | MIT OR Apache-2.0 | Windows, Linux |
| sha2 | 0.11.3 | MIT OR Apache-2.0 | Linux |
| shlex | 2.0.1 | MIT OR Apache-2.0 | Windows, Linux |
| signal-hook-registry | 1.4.9 | MIT OR Apache-2.0 | Linux |
| simd-adler32 | 0.3.10 | MIT | Windows, Linux |
| simd_helpers | 0.1.1 | MIT | Windows, Linux |
| simdutf8 | 0.1.5 | MIT OR Apache-2.0 | Windows, Linux |
| similar | 2.7.0 | Apache-2.0 | Windows, Linux |
| simplecss | 0.2.2 | Apache-2.0 OR MIT | Windows, Linux |
| siphasher | 1.0.5 | MIT OR Apache-2.0 | Windows, Linux |
| skrifa | 0.40.0 | MIT OR Apache-2.0 | Linux |
| skrifa | 0.42.1 | MIT OR Apache-2.0 | Windows, Linux |
| skrifa | 0.44.0 | MIT OR Apache-2.0 | Windows, Linux |
| slab | 0.4.12 | MIT | Windows, Linux |
| slotmap | 1.1.1 | Zlib | Windows, Linux |
| smallvec | 1.16.7 | MIT OR Apache-2.0 | Windows, Linux |
| smol | 2.0.2 | Apache-2.0 OR MIT | Windows, Linux |
| smol_str | 0.3.7 | MIT OR Apache-2.0 | Windows, Linux |
| socket2 | 0.6.7 | MIT OR Apache-2.0 | Linux |
| spin | 0.10.1 | MIT | Windows, Linux |
| spin | 0.9.9 | MIT | Windows, Linux |
| spirv | 0.4.0+sdk-1.4.341.0 | Apache-2.0 | Linux |
| stable_deref_trait | 1.2.1 | MIT OR Apache-2.0 | Windows, Linux |
| static_assertions | 1.1.0 | MIT OR Apache-2.0 | Windows, Linux |
| str_indices | 0.4.4 | MIT OR Apache-2.0 | Windows, Linux |
| strict-num | 0.1.1 | MIT | Windows, Linux |
| string_cache | 0.8.9 | MIT OR Apache-2.0 | Windows, Linux |
| string_cache_codegen | 0.5.4 | MIT OR Apache-2.0 | Windows, Linux |
| strum | 0.28.0 | MIT | Windows, Linux |
| strum_macros | 0.28.0 | MIT | Windows, Linux |
| subsetter | 0.2.6 | MIT OR Apache-2.0 | Windows, Linux |
| subtle | 2.6.1 | BSD-3-Clause | Windows, Linux |
| svg_fmt | 0.4.5 | MIT/Apache-2.0 | Windows, Linux |
| svgtypes | 0.16.2 | Apache-2.0 OR MIT | Windows, Linux |
| swash | 0.2.11 | Apache-2.0 OR MIT | Linux |
| syn | 2.0.119 | MIT OR Apache-2.0 | Windows, Linux |
| syn | 3.0.10 | MIT OR Apache-2.0 | Windows, Linux |
| synstructure | 0.14.0 | MIT | Windows, Linux |
| sys-locale | 0.3.2 | MIT OR Apache-2.0 | Windows, Linux |
| sysinfo | 0.31.4 | MIT | Windows, Linux |
| taffy | 0.16.1 | MIT | Windows, Linux |
| target-features | 0.1.6 | MIT OR Apache-2.0 | Windows, Linux |
| tendril | 0.4.3 | MIT/Apache-2.0 | Windows, Linux |
| termcolor | 1.4.1 | Unlicense OR MIT | Linux |
| thiserror | 1.0.69 | MIT OR Apache-2.0 | Linux |
| thiserror | 2.0.21 | MIT OR Apache-2.0 | Windows, Linux |
| thiserror-impl | 1.0.69 | MIT OR Apache-2.0 | Linux |
| thiserror-impl | 2.0.21 | MIT OR Apache-2.0 | Windows, Linux |
| tiff | 0.11.3 | MIT | Windows, Linux |
| tiny-keccak | 2.0.2 | CC0-1.0 | Linux |
| tiny-skia | 0.12.0 | BSD-3-Clause | Windows, Linux |
| tiny-skia-path | 0.12.0 | BSD-3-Clause | Windows, Linux |
| tinystr | 0.8.5 | Unicode-3.0 | Windows, Linux |
| tinyvec | 1.13.3 | Zlib OR Apache-2.0 OR MIT | Windows, Linux |
| tokio | 1.55.0 | MIT | Linux |
| toml | 0.8.23 | MIT OR Apache-2.0 | Windows, Linux |
| toml | 1.2.3+spec-1.1.0 | MIT OR Apache-2.0 | Windows, Linux |
| toml_datetime | 0.6.11 | MIT OR Apache-2.0 | Windows, Linux |
| toml_datetime | 1.1.3+spec-1.1.0 | MIT OR Apache-2.0 | Windows, Linux |
| toml_edit | 0.22.27 | MIT OR Apache-2.0 | Windows, Linux |
| toml_edit | 0.25.22+spec-1.1.0 | MIT OR Apache-2.0 | Windows, Linux |
| toml_parser | 1.1.7+spec-1.1.0 | MIT OR Apache-2.0 | Windows, Linux |
| toml_write | 0.1.2 | MIT OR Apache-2.0 | Windows, Linux |
| toml_writer | 1.2.0+spec-1.1.0 | MIT OR Apache-2.0 | Windows, Linux |
| tracing | 0.1.45 | MIT | Windows, Linux |
| tracing-attributes | 0.1.32 | MIT | Windows, Linux |
| tracing-core | 0.1.37 | MIT | Windows, Linux |
| triomphe | 0.1.17 | MIT OR Apache-2.0 | Windows, Linux |
| ttf-parser | 0.25.1 | MIT OR Apache-2.0 | Windows, Linux |
| typenum | 1.20.1 | MIT OR Apache-2.0 | Windows, Linux |
| unicode-bidi | 0.3.18 | MIT OR Apache-2.0 | Windows, Linux |
| unicode-bidi-mirroring | 0.4.0 | MIT/Apache-2.0 | Windows, Linux |
| unicode-ccc | 0.4.0 | MIT/Apache-2.0 | Windows, Linux |
| unicode-id | 0.3.7 | MIT OR Apache-2.0 | Windows, Linux |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 | Windows, Linux |
| unicode-linebreak | 0.1.5 | Apache-2.0 | Windows, Linux |
| unicode-normalization | 0.1.26 | (MIT OR Apache-2.0) AND Unicode-3.0 | Windows, Linux |
| unicode-properties | 0.1.3 | MIT/Apache-2.0 | Windows, Linux |
| unicode-script | 0.5.9 | MIT OR Apache-2.0 | Windows, Linux |
| unicode-segmentation | 1.14.0 | MIT OR Apache-2.0 | Windows, Linux |
| unicode-vo | 0.1.0 | MIT/Apache-2.0 | Windows, Linux |
| unicode-width | 0.2.3 | MIT OR Apache-2.0 | Windows, Linux |
| untrusted | 0.9.0 | ISC | Windows, Linux |
| ureq | 3.6.0 | MIT OR Apache-2.0 | Windows, Linux |
| ureq-proto | 0.7.2 | MIT OR Apache-2.0 | Windows, Linux |
| url | 2.5.9 | MIT OR Apache-2.0 | Windows, Linux |
| usvg | 0.49.0 | Apache-2.0 OR MIT | Windows, Linux |
| utf-8 | 0.7.6 | MIT OR Apache-2.0 | Windows, Linux |
| utf8-zero | 0.8.1 | MIT OR Apache-2.0 | Windows, Linux |
| utf8_iter | 1.1.0 | Apache-2.0 OR MIT | Windows, Linux |
| utf_types | 1.0.0 | Apache-2.0 OR MIT | Windows, Linux |
| uuid | 1.29.3 | Apache-2.0 OR MIT | Windows, Linux |
| v_frame | 0.3.9 | BSD-2-Clause | Windows, Linux |
| vcpkg | 0.2.15 | MIT/Apache-2.0 | Linux |
| version_check | 0.9.5 | MIT/Apache-2.0 | Windows, Linux |
| vswhom | 0.1.0 | MIT | Windows |
| vswhom-sys | 0.1.3 | MIT | Windows |
| waker-fn | 1.2.0 | Apache-2.0 OR MIT | Windows, Linux |
| walkdir | 2.5.1 | Unlicense/MIT | Windows, Linux |
| wasm-bindgen | 0.2.130 | MIT OR Apache-2.0 | Windows, Linux |
| wasm-bindgen-macro | 0.2.130 | MIT OR Apache-2.0 | Windows, Linux |
| wasm-bindgen-macro-support | 0.2.130 | MIT OR Apache-2.0 | Windows, Linux |
| wasm-bindgen-shared | 0.2.130 | MIT OR Apache-2.0 | Windows, Linux |
| wayland-backend | 0.3.17 | MIT | Linux |
| wayland-client | 0.31.15 | MIT | Linux |
| wayland-cursor | 0.31.14 | MIT | Linux |
| wayland-protocols | 0.32.13 | MIT | Linux |
| wayland-protocols-plasma | 0.3.12 | MIT | Linux |
| wayland-protocols-wlr | 0.3.12 | MIT | Linux |
| wayland-scanner | 0.31.11 | MIT | Linux |
| wayland-sys | 0.31.11 | MIT | Linux |
| web-time | 1.1.0 | MIT OR Apache-2.0 | Windows, Linux |
| webpki-root-certs | 1.0.12 | CDLA-Permissive-2.0 | Windows, Linux |
| webpki-roots | 1.0.12 | CDLA-Permissive-2.0 | Windows, Linux |
| weezl | 0.1.12 | MIT OR Apache-2.0 | Windows, Linux |
| wgpu | 31.0.1 | MIT OR Apache-2.0 | Linux |
| wgpu-core | 31.0.1 | MIT OR Apache-2.0 | Linux |
| wgpu-core-deps-linux-android-bsd | 31.0.1 | MIT OR Apache-2.0 | Linux |
| wgpu-hal | 31.0.1 | MIT OR Apache-2.0 | Linux |
| wgpu-naga-bridge | 31.0.1 | MIT OR Apache-2.0 | Linux |
| wgpu-sync | 31.0.1 | MIT OR Apache-2.0 | Linux |
| wgpu-types | 31.0.1 | MIT OR Apache-2.0 | Linux |
| which | 8.0.7 | MIT | Windows |
| winapi | 0.3.9 | MIT/Apache-2.0 | Windows |
| winapi-util | 0.1.11 | Unlicense OR MIT | Windows |
| windows | 0.57.0 | MIT OR Apache-2.0 | Windows |
| windows | 0.61.3 | MIT OR Apache-2.0 | Windows |
| windows | 0.62.2 | MIT OR Apache-2.0 | Windows |
| windows-capture | 1.5.0 | MIT | Windows |
| windows-collections | 0.2.0 | MIT OR Apache-2.0 | Windows |
| windows-collections | 0.3.2 | MIT OR Apache-2.0 | Windows |
| windows-core | 0.57.0 | MIT OR Apache-2.0 | Windows |
| windows-core | 0.61.2 | MIT OR Apache-2.0 | Windows |
| windows-core | 0.62.2 | MIT OR Apache-2.0 | Windows |
| windows-future | 0.2.1 | MIT OR Apache-2.0 | Windows |
| windows-future | 0.3.2 | MIT OR Apache-2.0 | Windows |
| windows-implement | 0.57.0 | MIT OR Apache-2.0 | Windows |
| windows-implement | 0.60.2 | MIT OR Apache-2.0 | Windows |
| windows-interface | 0.57.0 | MIT OR Apache-2.0 | Windows |
| windows-interface | 0.59.3 | MIT OR Apache-2.0 | Windows |
| windows-link | 0.1.3 | MIT OR Apache-2.0 | Windows |
| windows-link | 0.101.0 | MIT OR Apache-2.0 | Windows |
| windows-link | 0.2.1 | MIT OR Apache-2.0 | Windows |
| windows-numerics | 0.2.0 | MIT OR Apache-2.0 | Windows |
| windows-numerics | 0.3.1 | MIT OR Apache-2.0 | Windows |
| windows-registry | 0.6.1 | MIT OR Apache-2.0 | Windows |
| windows-result | 0.1.2 | MIT OR Apache-2.0 | Windows |
| windows-result | 0.3.4 | MIT OR Apache-2.0 | Windows |
| windows-result | 0.4.1 | MIT OR Apache-2.0 | Windows |
| windows-strings | 0.4.2 | MIT OR Apache-2.0 | Windows |
| windows-strings | 0.5.1 | MIT OR Apache-2.0 | Windows |
| windows-sys | 0.101.0 | MIT OR Apache-2.0 | Windows |
| windows-sys | 0.61.2 | MIT OR Apache-2.0 | Windows |
| windows-targets | 0.52.6 | MIT OR Apache-2.0 | Windows |
| windows-threading | 0.1.0 | MIT OR Apache-2.0 | Windows |
| windows-threading | 0.2.1 | MIT OR Apache-2.0 | Windows |
| windows_x86_64_msvc | 0.52.6 | MIT OR Apache-2.0 | Windows |
| winnow | 0.7.15 | MIT | Windows, Linux |
| winnow | 1.0.5 | MIT | Windows, Linux |
| winreg | 0.56.0 | MIT | Windows |
| winresource | 0.1.34 | MIT | Windows, Linux |
| write-fonts | 0.48.1 | MIT OR Apache-2.0 | Windows, Linux |
| writeable | 0.6.4 | Unicode-3.0 | Windows, Linux |
| x11 | 2.21.0 | MIT | Linux |
| x11rb | 0.13.2 | MIT OR Apache-2.0 | Linux |
| x11rb-protocol | 0.13.2 | MIT OR Apache-2.0 | Linux |
| xcb | 1.7.1 | MIT | Linux |
| xcursor | 0.3.12 | MIT | Linux |
| xkbcommon | 0.8.0 | MIT | Linux |
| xkeysym | 0.2.1 | MIT OR Apache-2.0 OR Zlib | Linux |
| xml5ever | 0.18.1 | MIT OR Apache-2.0 | Windows, Linux |
| xmlwriter | 0.1.0 | MIT | Windows, Linux |
| xmp-writer | 0.3.4 | MIT OR Apache-2.0 | Windows, Linux |
| xxhash-rust | 0.8.21 | BSL-1.0 | Windows, Linux |
| y4m | 0.8.0 | MIT | Windows, Linux |
| yazi | 0.2.2 | Apache-2.0 OR MIT | Linux |
| yeslogic-fontconfig-sys | 6.0.2 | MIT | Linux |
| yoke | 0.8.4 | Unicode-3.0 | Windows, Linux |
| yoke-derive | 0.8.4 | Unicode-3.0 | Windows, Linux |
| zbus | 5.19.0 | MIT | Linux |
| zbus | 6.8.0 | MIT | Linux |
| zbus-lockstep | 0.5.2 | MIT | Linux |
| zbus-lockstep-macros | 0.5.2 | MIT | Linux |
| zbus_macros | 5.19.0 | MIT | Linux |
| zbus_macros | 6.8.0 | MIT | Linux |
| zbus_names | 4.3.5 | MIT | Linux |
| zbus_utils | 6.2.0 | MIT | Linux |
| zbus_xml | 5.2.1 | MIT | Linux |
| zcheapstr | 1.4.0 | MIT | Linux |
| zed-font-kit | 0.3.0 | MIT OR Apache-2.0 | Linux |
| zed-scap | 0.3.0 | MIT | Windows, Linux |
| zed-xim | 0.3.0 | MIT | Linux |
| zed-xim-ctext | 0.3.0 | MIT | Linux |
| zed-xim-parser | 0.3.0 | MIT | Linux |
| zeno | 0.3.3 | Apache-2.0 OR MIT | Linux |
| zerocopy | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | Windows, Linux |
| zerocopy-derive | 0.8.66 | BSD-2-Clause OR Apache-2.0 OR MIT | Windows, Linux |
| zerofrom | 0.1.8 | Unicode-3.0 | Windows, Linux |
| zerofrom-derive | 0.1.8 | Unicode-3.0 | Windows, Linux |
| zeroize | 1.9.2 | Apache-2.0 OR MIT | Windows, Linux |
| zeroize_derive | 1.5.0 | Apache-2.0 OR MIT | Windows, Linux |
| zerotrie | 0.2.5 | Unicode-3.0 | Windows, Linux |
| zerovec | 0.11.9 | Unicode-3.0 | Windows, Linux |
| zerovec-derive | 0.11.7 | Unicode-3.0 | Windows, Linux |
| zgvariant | 2.0.0 | MIT | Linux |
| zgvariant_derive | 2.0.0 | MIT | Linux |
| zlib-rs | 0.6.10 | Zlib | Windows, Linux |
| zmij | 1.0.23 | MIT | Windows, Linux |
| zocket | 0.2.1 | MIT | Linux |
| zoter | 0.3.0 | MIT | Linux |
| zruntime | 0.2.5 | MIT | Linux |
| zune-core | 0.5.5 | MIT OR Apache-2.0 OR Zlib | Windows, Linux |
| zune-inflate | 0.2.55 | MIT OR Apache-2.0 OR Zlib | Windows, Linux |
| zune-jpeg | 0.5.17 | MIT OR Apache-2.0 OR Zlib | Windows, Linux |
| zvariant | 5.15.1 | MIT | Linux |
| zvariant_derive | 5.15.1 | MIT | Linux |
| zvariant_utils | 4.2.0 | MIT | Linux |
