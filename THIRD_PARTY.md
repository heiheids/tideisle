# 第三方声明 · Third-party notices

以下内容保留原作者的版权与许可。分发时请保留相关声明。  
The following components retain their original copyright and licenses. Preserve the applicable notices when redistributing them.

| 组件 / Component | 许可 / License |
| --- | --- |
| [Macroquad](vendor/macroquad/) — local fork | [MIT](vendor/macroquad/LICENSE-MIT) OR [Apache-2.0](vendor/macroquad/LICENSE-APACHE) |
| [Miniquad](vendor/miniquad/) — local fork | [MIT](vendor/miniquad/LICENSE-MIT) OR [Apache-2.0](vendor/miniquad/LICENSE-APACHE) |
| [Noto Sans SC subset](assets/chinese.ttf) · [font script](art/font.py) | [SIL Open Font License 1.1](assets/OFL.txt) |

[Cargo.lock](Cargo.lock) 固定其余 Rust 依赖版本。可运行 `cargo metadata --locked --format-version 1` 查看各包声明的许可及清单位置。发布二进制文件时，请按实际链接的依赖附上所需声明。

[Cargo.lock](Cargo.lock) pins the Rust dependencies. Run `cargo metadata --locked --format-version 1` for package license declarations and manifest paths. Include the notices required by the dependencies linked into your distribution.
