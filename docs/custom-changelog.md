# LMB 自用预览版 custom.5 更新日志

> 本文件随代码一起跟踪，记录 `preview/v0.8.1-custom` 分支从 `v0.8.1-custom.4`（dca61dd）到 `v0.8.1-custom.5`（c724cb7）的全部变化：37 个上游 PR、合并适配、6 个本地提交（含最终色彩方案）、验证、产物哈希与未合并清单。

基于上游 larp-more-better `v0.8.1`（`82a3657af3d76bd4daaa305663344a59ff32d8b5`，含 v0.8.0）的 fork 自用预览版，不是上游官方发布。

- 仓库：https://github.com/lingogogogo/larp-more-better
- 分支：`preview/v0.8.1-custom`
- 代码提交：`c724cb775e619949af029aa9637b80e872522ce5`（`c724cb7 feat(colour): independent colour temperature; RGB-only yellow filter`）
- Tag 目标 / 最终提交：`fc2e1de50f2b0c3bb090d22f565adee2b4786b94`（`fc2e1de docs: add comprehensive custom.5 changelog`）
- 标签：`v0.8.1-custom.5`（annotated）；GitHub prerelease：https://github.com/lingogogogo/larp-more-better/releases/tag/v0.8.1-custom.5
- 上一版 custom.4：`dca61ddf8f76d4ac18a80d03f6d435b79f5b6520`（tag `v0.8.1-custom.4`）
- 相对 custom.4 新增 **43 个提交**：37 个上游 PR（cherry-pick 原始提交，共 37 个提交）+ 6 个本地提交
- 已推送到 fork `lingogogogo/larp-more-better`：分支 `preview/v0.8.1-custom`（dca61dd..fc2e1de）与标签 `v0.8.1-custom.5`
- 安装目录：`D:\GTA6\LMB-v0.8.1-custom.5`（由 custom.4 整目录复制后覆盖三件套；`D:\GTA6\LMB-v0.8.1-custom.4` 保留为旧版回退）
- 旧备份 custom.3 已删除；其 `data` 完整备份在 `D:\GTA6\LMB-v0.8.1-custom.3-存档备份\data`（557 文件 / 105 MB，含 saves、7 个 saves-backup-v1-*、save-backups、achievements 等）
- DLSS 5：仍搁置。本版不含 02:46 试过的 DLSS 5 实时开关 WIP（已回退）；用户自备模型仍在 `bin/dlssnr/fp8/nvngx_dlssnr.dll`，`lmb.toml` 中 `dlss_nr = false`

一、合并的上游 PR（37 个）
----------------------------------------------------------------

### 画面 / 上采样 / 帧生成 / 色彩

- **#599（Amelo32）Streamline 帧生成独立 present 队列**：Streamline DLSS 帧生成改到自己的原生 DIRECT 队列 present，不再挤在图形队列；修复相关卡顿。默认开，`LARP_SL_PRESENT_QUEUE=0` 恢复旧行为。（Cache: NONE）
- **#670（RafaelHGOliveira）实时去黄滤镜 Colour Filter**：新增 `color_filter` / `LARP_COLOR_FILTER` 实时去黄，0 默认不改变画面；本 fork 在此基础上扩展到 0–200%（见本地改动）。
- **#671（typewordgorkem）Frame Warp 支持 SDL 手柄**：SDL 默认手柄源现在发布右摇杆输入给 Frame Warp，并用相机自身 tick 计算右摇杆领先量。
- **#672（typewordgorkem）Frame Warp 支持 Streamline 帧生成**：`frame_warp_with_fg` 在 Streamline present 路径也生效（原本只有 host-paced present 会 warp）；自动保留已应用的 distortion / BUFFER_BIDIRECTIONAL_DISTORTION 与 warped hold。
- **#673（davemathews12）上采样后按输出尺寸流式加载 detail 纹理**：修复 DLSS / FSR / 降渲染分辨率下招牌、绘画、贴花、涂装近距离模糊（渲染尺度相关 #668）。
- **#682（NocturnEdgeZOI）线缆抗锯齿 Cable Anti-Aliasing**：上采样感知的 Phone-Wire AA + 延迟 IGN dither，修复 DLSS / FSR / XeSS / DittoSR / 超分/快速镜头运动下架空电线断裂、点状/棋盘格；新增 `graphics.cable_aa` / `LARP_CABLE_AA`（默认 on，Live）。Cache: FULL（新增 `cable_aa` / `cable_aa_dither` 等 shader 规则）。
- **#644（davemathews12）`LARP_RT_ULTRA=gi` 光追超预设**：缩短 RT 全局光照/局部阴影历史（减少移动物体尾迹噪点）且不增加光线数；默认不变，opt-in。
- **#605（davemathews12）手机照片按块行距读取**：图片导出 reader 不再用游戏未填充 row pitch（修手机相册黑图，相关 #64）。
- **#606（davemathews12）readback 支持目标角落与尺寸**：texture→buffer copy 支持从任意角落/尺寸回读（修手机自拍预览黑图，相关 #64）。
- **#609（harshagarwalnyu）启动设置 schema 补 `fg_camera`**：列出 projection / synced / real，修复 `menu_variables_take_kept_values_literally` 测试失败。
- **#627（Amelo32）宽于 16:9 的 DSR 输出修启动崩溃**：任何宽于 16:9 的输出尺寸（DSR / DLDSR 等）走 native ultrawide 输出，不再仅限于原七种尺寸。
- **#603（harshagarwalnyu）新增 3840×1080 分辨率选项**：启动器与 F10 分辨率下拉加入 3840×1080（引擎原生 ultrawide 路径支持）。
- **#602（harshagarwalnyu）文档：lmb.toml AZERTY 移动键示例**：ZQSD 移动、W 瞄准、A 掩体（避免 Z/Q 触发双动作）；并指出标题忽略 bindings.ini 当 `lmb.toml` 存在时。

### 性能 / 显存 / 稳定性 / GPU 基础设施

- **#613（davemathews12）descriptor 视图暂缓释放**：`touch` 由每 8 帧改每 3 帧标记在用，sweep 不再每帧丢弃并重建常驻绑定视图（自 v0.6.2 起的性能问题）。
- **#614（davemathews12）poolheap 瓦片错位修复**：tiled alias pool 跨空洞与重复页时 `tile_layout` 给两个纹理分到同一共享 tile 互相覆盖的问题；瓦片编号跟随标题地址而非成员内第 n 页。
- **#622（davemathews12）小显存卡保留部分 let-go mip**：卡显存 <19.5 GiB 且仍低于内存目标时，`Store::trim_inner` 不再把 let-go mip 缓存清空。
- **#623（davemathews12）DirectStorage 读盘默认普通 I/O 优先级**：流式读档的 worker 不再默认 `IoPriorityHintLow`（SSD 上提升加载）；`LARP_DSTORAGE_LOW_IO_PRIO=1` 可恢复旧行为。
- **#678（black-reaper000）descriptor 多字 CAS 重试**：`AtomicSlotPool` 多字 slot claim 因无关位变化导致 CAS 失败的问题（#653/#453/#492 相关，独立于 #492 的整除 64 打包修复）。
- **#694（voiceovarian1-max）启动器 nv_heap 与存档备份文件竞争修复**：`nv_heap` 状态 JSON 更新加 `.heap.lock` 锁；存档备份目录原子创建，避免并发损坏。
- **#640（davemathews12）启动器崩溃建议按厂商**：AMD / Intel 显卡崩溃后不再被引导去查 NVIDIA shader heap。
- **#615（davemathews12）崩溃报告识别一位偏差地址**：诊断崩溃地址恰好只错一位（如 ±2^42）的情况（#546、#503 案例）。
- **#676（davemathews12）崩溃报告不把远地址当 descriptor slot**：不再把离 heap 很远的故障地址除以 slot 大小后报成明显不可能的 slot 号。
- **#679（davemathews12）最长帧耗时分解日志**：飞行记录器的 submit / present 等时间点进入每 5 秒最长帧报告，便于定位卡顿来源。
- **#617（davemathews12）键鼠关闭（手柄模式）仍识别菜单/暂停**：`mousehook::pause_state()` 不再只依赖鼠标 hook 才设置的 BASE/WARP_BASE，修正暂停/前端/载入界面判定。
- **#621（Anon0ne）F10 退出到桌面加确认**：改为 Yes / No 选择，默认 No，防双击或连按确认键直接退出丢进度。
- **#674（davemathews12）VISE 在线安装无校验拒绝**：下载后若 SHA256SUMS.txt 获取/解析失败或未列出 bundle，则拒绝安装而非跳过校验。
- **#680（davemathews12）启动器自检 LMB 自身文件**：缺 `D3D12\D3D12Core.dll`（须在 larp.exe 旁）或 `bin` 缺 `SDL3.dll` 时直接提示（避免误报 0x887E0003 Direct3D 12 设备创建失败）。
- **#607（davemathews12）小显存选大预设警告**：<12 GB 显卡选 PS5 Pro / High-End PC 预设时启动器给出警告（#547：8 GB RTX 4060 选 PS5 Pro 导致贴图模糊）。
- **#688（MaximiliumM）force on-foot 改为可绑定键**：不再固定 F5 切换强制步行/关键盘驾驶（mod 菜单也用 F5）；改为 `controls.bindings` 的 `force_on_foot` 绑定键，默认不绑定。如需旧行为在 `[controls.bindings]` 写 `force_on_foot = "F5"`。
- **#685（MaximiliumM）手柄短暂断连保持 20 秒**：蓝牙/松脱导致的短暂掉线不再立刻报断开且无法重连；宽限由 `LARP_PAD_RECONNECT_GRACE_MS` 控制（默认 20000）。
- **#684（MaximiliumM）拍照模式快门保存 PNG**：`XAppCaptureTakeScreenshot` 不再返回不支持，按快门保存 `photo_<date>_<time>.png` 到 screenshots 目录（`LARP_SCREENSHOT_DIR`，默认用户 Pictures）；`LARP_PHOTO_HDR_COPY=1` 另存 JXR。
- **#705（voiceovarian1-max）HLE VFS 长路径与 GetDiskFreeSpaceW 修复**：调用 `GetDiskFreeSpaceW` 前剥 `\\?\` / `\\?\UNC\` 前缀；统一 UNC 与普通路径的 `.` / `..` / 斜杠归一化。
- **#706（voiceovarian1-max）XTaskQueueGetPort 空 handle 修 E_INVALIDARG**：之前 null handle 会写 null port 并返回 S_OK；现在直接返回 E_INVALIDARG。
- **#707（voiceovarian1-max）HLE 伪句柄与长路径**：`DisableThreadLibraryCalls` 对 HLE 伪句柄/标题镜像返回 1（与 FreeLibrary 一致）；`host_override` 支持长路径。
- **#708（voiceovarian1-max）天气列表为空返回 Act::Nothing**：`Brain::think` 不再在无可用天气时强行请求 `Kind::Clouds`。
- **#709（voiceovarian1-max）shader 覆盖率检查读 ISG1 掩码**：`inspect_ps_for_rect` 不再只看 `e.usage != 0`（host_signature 将其留 0），正确识别零 GS rect 输入。
- **#710（voiceovarian1-max）wave64 DPP16 / wave32 host 修复**：`console_lane()` 在 halves 模式返回正确 console lane；`v_readfirstlane_b32` 在 wave32 host 上受 guard 保护。

二、合并冲突与合入后的适配 / 修正
----------------------------------------------------------------

- **#613 与本地 HotEntry/ColdEntry 表拆分的适配**：保留 HEAD 的 `HotEntry` / `TablePage` 结构，同时引入 `TOUCH_FRAMES = 3` 与 `touch_every()`；PR 带来的 `idle_tests` 改为使用 `EntryRef`、`e.hot.key` / `e.used`，语义等价于 PR 的 3 帧暂缓释放。
- **#627 与既有 3840×1080 列表合并**：`is_native_ultrawide` 保留 3840×1080 等列表；新增 `wider = w*9 > h*16 && w <= 16384 && h >= 720; listed || wider`，显式列出的尺寸与任意更宽尺寸都走 native 输出。
- **#644 文档冲突**：`docs/environment-variables.md` 同时保留 HEAD 的 `LARP_DEEP_BARRIERS` / `LARP_RT_TL_REFIT` 等行并加入 `LARP_RT_ULTRA`。
- **#672 与既有多条 present 路径合并**：同时保留我们的 `adjusts`（planes adjust）、`warped`（framewarp late record）、`copy_presented` / `copy_presented_from`（#444/#599 后重写）与 #672 的 Streamline 帧生成 Frame Warp；`tag_on_list` 同时接收 `adjust: Option<&Host>` 与 `warped: Option<framewarp::late::Warped>`；`slfg` 内 distortion / BUFFER_BIDIRECTIONAL_DISTORTION / warped hold 保留。
- **#685** 只用其代码改动，文档行与 HEAD 手工合并；**#686**（多手柄跟随）在 `gameinput.rs` 与 #685 的 Hub 字段/static/测试冲突未解，未合并；**#683** 未合（等上游 0.8.2）。
- **#682 合入后计数与文案**：`crates/larp-ingame-ui/src/settings.rs` `SETTING_COUNT` 204 → 205（后续加 Colour Temperature 再到 206）；`crates/larp-hle/src/settings/inbox.rs` `REGISTRY.len()` 108 → 109 → 110，live 37 → 38 → 39（新增 #682 CableAa、ColourTemperature；中间曾加入又移除 ColorFilterMethod）；补充 #670 Colour Filter / #682 Cable Anti-Aliasing 的简中标签与说明，以及 launcher 中文 “Cable anti-aliasing: 线缆抗锯齿”。

三、本地自用提交（6 个，按顺序）
----------------------------------------------------------------

### 7cf5e42 — 成就系统中文化 + 合并 UI 文案
- `crates/larp-ui/src/zh_cn/catalog.rs`：新增 116 条：55 个奖杯名称 + 55 条描述 + Achievement Unlocked / Secret Achievement Unlocked / All Achievements Unlocked · Mythic / Imported / Mythic / Achievement 等；英文 canonical 目录保持不变（保持 FNV 指纹与 launcher 端一致）。
- `crates/larp-ui/src/zh_cn.rs` expand()：动态模板 “Achievement Unlocked · 15G”→“成就已解锁 · 15G”、“Secret Achievement Unlocked · 15G”→“秘密成就已解锁 · 15G”、“All Achievements Unlocked · Mythic”→“全部成就已解锁 · 神话级”、“Test Preview · X”→“测试预览 · …”、“Progress · …”→“进度 · …”；原有 `N / M Unlocked` 与 `name (count)` 复用。测试加入 7 条样例（Pest Control、Reach 100% completion 等）。
- F10 成就页/提示、Colour Filter、Cable Anti-Aliasing 等中文补齐；launcher 中文补 “Cable anti-aliasing: 线缆抗锯齿”。

### d20a5e9 — 暗角旧 override 迁移 + F10 实时联动 title 侧 screenfx
- 根因：旧 `lmb.toml [overrides]` 里的 `LARP_AIM_VIGNETTE` / `LARP_DARK_EDGES` 会把启动器 Aim vignette / Screen vignette 行锁死为 Overridden，F10 也被锁定；而 F10 的 Vignette 实时切换此前只改 tonemap、不驱动 title 侧的 screenfx 暗边。
- 两份 `crates/larp-settings-core/src/toml/migration.rs`（根 + launcher）新增迁移：`LARP_AIM_VIGNETTE → graphics.aim_vignette`；`LARP_DARK_EDGES`/`LARP_VIGNETTE` → `graphics.vignette`；`LARP_TITLE_VIGNETTE` → 两者；移除旧 override，附单测。
- `apps/larp/src/run.rs`：始终安装 title 侧 screenfx hook（build 不匹配仅告警，不再只在开局关暗角时安装）。
- `crates/larp-hle/src/settings/overlay.rs`：F10 `Vignette` 实时分支同时调 `tonemap::set_vignette_off(off)` 与 `screenfx::set_dark_edges(off)`。
- 用户 `lmb.toml` 已迁移：删 `[overrides]` 的旧暗角两键，`[graphics]` 写 `aim_vignette = false`，原有 `vignette = false` 保持；`[overrides]` 仅余 `LARP_MENU_FG_PAUSE`、`LARP_PLUGIN_HOST`。备份 `lmb.toml.bak_pre_vignette_ui_20261223`。语义：`vignette=false` 去屏幕渐变/基础暗角；`aim_vignette=false` 关瞄准与高速移动的 spotmeter 暗角；Vignette/F10 实时，Aim 需重启。

### 7fce1b0 — Colour Filter 接上启动器 + F10 普通模式
- 根/launcher 两份 `crates/larp-settings-core/src/registry.rs` 在 DepthOfField 后新增 `ColorFilter`（graphics / color_filter / “Colour filter” / Live / UserPersonal / 0%..200% 九档 / 默认 0% / Engine LARP_COLOR_FILTER）；launcher 中文 “Colour filter”。
- `crates/larp-hle/src/settings/lmb_config.rs`：`game_setting_location` 加 `color_filter → ("graphics", key)`；`CANONICAL_GAME_KEYS` 加 `("graphics","color_filter","color_filter")`，引擎文本 `"50%"` ↔ lmb.toml `[graphics] color_filter = "50%"`，启动器与 F10 共用同一 canonical key。
- `crates/larp-ingame-ui/src/settings.rs`：`ColorFilter` 由 `game_row!`（advanced:true）改为显式 `SettingSpec`，`advanced: false`，Display & HDR 普通模式可见。

### 61437d6 — Colour Filter 上限 0–200%
- `crates/larp-gpu/src/planes.rs`：`ask_color_filter` clamp 0..=200；shader 线性外推：每 100% 蓝最多抬升 30% 蓝光（`0.30 * rgb.b`），200% 为 60%；注释同步。
- `crates/larp-game/src/settings.rs`：ColorFilter choices 增 125%/150%/175%/200%，共 9 档，about 改 200%；`crates/larp-hle/src/settings.rs env_value` 解析范围 0..=200；两份 registry choices 同步 9 档；F10 blurb、zh_cn、10 locales、docs/environment-variables.md 改 0–200%。

### 16eb809 — （已被 c724cb7 取代）两框方案选择 + 强度
- 曾加入 `ColorFilterMethod` 选择（RGB lift / Perceptual CIE Lab 锁 L*），GPU 层按 method 路由同一强度。用户实测 RGB 可用、感知法导致画面色系异常，且提出以游戏默认 4600K 为基准做纯色温；该提交的所有 method 选择与感知路径在 c724cb7 中已删除，最终版本不包含它们（仅保留在 git 历史）。

### c724cb7 — 最终色彩方案：独立色温 + 单一 RGB 滤镜
- **删除** `COLOR_FILTER_METHOD`、`ask_color_filter_method`、`color_filter_method()`、CIE Lab 感知路径与所有 `color_filter_method` 设置/翻译/文档行；`Target::ColorFilterMethod`、registry `ColorFilterMethod`、F10/launcher 的方法选择框、env `LARP_COLOR_FILTER_METHOD` 全部移除。
- **Colour Filter / 色彩滤镜强度（单一值，RGB 方案）**：0 / 25 / 50 / 75 / 100 / 125 / 150 / 175 / 200%。公式保持 RGB 提蓝：`lift = strength * clamp(min(r,g) - b, 0, 0.30*b)`；`rgb += lift * (0, 0, 1 - c)`，c=0.0722（SDR Rec.709）或 0.0593（HDR Rec.2020）。新增色域保护：若某通道超过峰值（SDR 1.0 / HDR 10000 nit），`top > peak` 时 `pull = saturate((top - peak) / max(top - Y, 1e-6))`，`rgb = lerp(rgb, (Y,Y,Y), pull)`——两端同为原线性亮度 Y，因此 200% 也不会截断掉亮，Y 严格不变。
- **Colour Temperature / 色温（独立设置）**：默认 **4600K（游戏自带暖色调，不改动）**；可选 4600K / 5000K / 5500K / 6000K / 6500K / 7000K / 7500K / 8000K / 9000K / 10000K。实现为纯白平衡通道增益：用 daylight locus（D-series，4000–7000 / 7000–25000 两段公式）求源 4600K 与目标 K 的白点 XYZ（Y=1），经 Rec.709（SDR）/ Rec.2020（HDR）逆矩阵转线性 RGB，`gains = rgb(target) / rgb(4600)`；4600K 返回 `[1,1,1]`，白点亮度归 1。SDR 增益示例：→5000K ≈ [0.943, 1.013, 1.137]；→5500K ≈ [0.885, 1.025, 1.297]；→6000K ≈ [0.839, 1.033, 1.443]；→6500K ≈ [0.801, 1.038, 1.575]；→7000K ≈ [0.771, 1.042, 1.695]；→8000K ≈ [0.723, 1.047, 1.903]；→9000K ≈ [0.688, 1.049, 2.073]；→10000K ≈ [0.661, 1.050, 2.213]。HDR（Rec.2020）@6500K ≈ [0.887, 1.021, 1.484]。数字越大越冷，6500K 约等于把 4600K 暖黄中和到中性白。
- GPU 接口：`COLOUR_TEMPERATURE_DEFAULT/MIN = 4600`、`MAX = 10000`；`ask_colour_temperature(kelvin: f64)` clamp 4600..=10000（NaN→4600）；`colour_temperature()`；`daylight_xy` / `daylight_rgb` / `temperature_gains(kelvin, hdr)`。`Colours { exposure_mul, yellow_cut, temp_gain:[f32;3], hdr }`；CONSTANTS 8（exposure_mul, paper_white_nits, flags, bar_u_scale, yellow_cut, temp_gain_r/g/b）。shader 在线性域先做 RGB 提蓝（含色域保护），再 `rgb *= float3(temp_gain_r,g,b)`；两个设置独立可同时生效。`adjusts_scene() = exposure_active() || colour_filter != 0 || colour_temperature != 4600`。
- 设置/UI：`Target::ColourTemperature`；Setting key `color_temperature`，label “Colour temperature”，choices 4600K…10000K 十档，默认 `4600K`，When::Now，env `LARP_COLOR_TEMPERATURE`。`larp-hle` env_value 解析 `"6500K"`/`"6500k"`/`"6500"`（1000–20000 输入再 clamp 4600–10000）；apply 调 `ask_colour_temperature(value.unwrap_or(4600.0))`。`lmb_config` canonical `[graphics] color_temperature`。两份 registry：ColorFilter 后加 `ColourTemperature` (“Colour temperature”，graphics.color_temperature，Live，UserPersonal，4600K..10000K，默认 4600K，LARP_COLOR_TEMPERATURE)。F10 Display & HDR 普通模式依次显示 **Colour Filter**（Slider，0–200%）与 **Colour Temperature**（Slider，4600–10000K），中文 caption “色彩滤镜强度” / “色温”；overlay `Link::Opt` 分支加入 ColourTemperature。
- 计数/翻译：F10 `SETTING_COUNT` 206；inbox `REGISTRY.len()=110`、live 39；10 个 locales 删除 `setting.color_filter_method.*`，新增 `setting.color_temperature.label/about`（zh-CN 色温 / zh-TW 色溫，其余英文文案）；launcher zh-CN 删除原方法/RGB lift/Perceptual/Temperature(white balance) 键，新增 `"Colour temperature": "色温"`，`"Colour filter": "色彩滤镜强度"`；docs/environment-variables.md 删除 `LARP_COLOR_FILTER_METHOD`，新增 `LARP_COLOR_TEMPERATURE`（4600..10000，默认 4600），`LARP_COLOR_FILTER` 说明标为 RGB 法 0..200。
- 用户 custom.5 `lmb.toml`：备份 `lmb.toml.bak_pre_temp_mode_20261223`；删除 `color_filter_method = "RGB lift"`，在 `color_filter = "0%"` 后加 `color_temperature = "4600K"`。当前 `[graphics]` 下两者为 `color_filter = "0%"`、`color_temperature = "4600K"`。

四、最终行为速查
----------------------------------------------------------------

| 设置（中文） | lmb.toml | 环境变量 | 范围 / 默认 | 位置 / 生效 |
|---|---|---|---|---|
| Colour Filter / 色彩滤镜强度 | `[graphics] color_filter` | `LARP_COLOR_FILTER` | `0%`..`200%`（9 档：0/25/50/75/100/125/150/175/200）默认 `0%` | 启动器 Graphics、F10 → Display & HDR（普通模式）；实时 |
| Colour Temperature / 色温 | `[graphics] color_temperature` | `LARP_COLOR_TEMPERATURE` | `4600K`..`10000K`（10 档：4600/5000/5500/6000/6500/7000/7500/8000/9000/10000）默认 `4600K` | 同上；实时 |
| Aim vignette / 瞄准暗角 | `[graphics] aim_vignette` | 旧 `LARP_AIM_VIGNETTE` 自动迁移 | `true`/`false`，用户当前 `false` | 启动器 Graphics、F10 → Aim & speed vignette；重启生效 |
| Screen vignette / 暗角 | `[graphics] vignette` | 旧 `LARP_DARK_EDGES` 等自动迁移 | `true`/`false`，用户当前 `false` | 启动器 Graphics、F10 → Vignette (Dark Edges)；实时（tonemap + screenfx） |
| Cable AA / 线缆抗锯齿 | `[graphics] cable_aa` | `LARP_CABLE_AA` | `on`/`off`，默认 `on` | 启动器 Graphics、F10 → Display & HDR；实时 |

说明：Colour Filter 0–100% 与之前观感一致，125–200% 为线性加强；200% 时溢出按同亮度中性色压缩，不丢线性亮度。Colour Temperature 是纯白平衡增益（整幅画面包括灰/白一起偏冷，不是只挑黄），与 Colour Filter 互相独立可叠加。

五、验证
----------------------------------------------------------------

- 根工作区 `vc_cargo_v070.cmd check --workspace` ✓；launcher `vc_cargo_v070_launcher.cmd check --workspace` ✓。
- `larp-gpu`：`the_colour_filter_is_off_by_default_and_clamped` ✓、`the_colour_temperature_is_a_white_balance_gain_from_4600k` ✓（4600 默认=恒等；clamp 3000→4600、12000→10000；NaN→4600；SDR 6500 增益约 0.801/1.038/1.575；4600 白点 Y=1 经增益后目标白点 Y=1；HDR 6500 增益蓝>1.4 红<0.95 且 Y=1；RGB 滤镜与色温暖度增益可同时生效、UI 层强制恒等）、`the_plane_pass_shaders_compile_with_the_side_bar_mapping` ✓（D3DCompile 编译 shader 成功）。
- `larp-game --lib settings` 3/3；`larp-ingame-ui --lib settings` 23/23；`larp-ui --lib zh_cn` 2/2；`larp-hle --lib settings::lmb_config::tests` 50/50；`larp-hle --lib settings::inbox::tests::registry_counts` 1/1；`larp-settings-core` 根与 launcher 各 12 + 34；launcher `--lib --test-threads=1` 287/287。
- 数值模拟（Python 独立复算）：RGB 法 200% 下 SDR/HDR 输出 max ≤ peak 且 Y 前后比 1.000000；色温 4600→目标增益下源白点映射到目标白点亮度 1。
- **GPU pixel_tests 未能运行**：本机测试主机报 `0x887E0003 主机 exe 的 D3D12 SDK 版本配置无效`（环境限制，非断言失败）；shader 仅通过 D3DCompile 编译测试与 CPU 数值核对，实际观感经用户在实机确认“测试了，没问题”（c724cb7 这一版色温/滤镜）。
- 用户此前实测：RGB 滤镜方案可用；感知/L* 方案导致画面色系异常 → 已删除（c724cb7）。

六、构建产物与安装（最终版，custom.5 第五次构建 2026-12-23 21:36）
----------------------------------------------------------------

- `D:\GTA6\LMB-v0.8.1-custom.5\bin\larp.exe`（x86-64-v3，45,135,360 B）：`71314261a16cfb868eb8960a8742ee5b016adf461606b041fc5332686e952c1f`
- `D:\GTA6\LMB-v0.8.1-custom.5\bin\larp-znver5.exe`（znver5，45,653,504 B）：`f15c4739a69a0a7afca0fc564a848f2360d4d56e8e8ec7110b087b0fd4f1ec23`
- `D:\GTA6\LMB-v0.8.1-custom.5\larp-launcher.exe`（10,934,272 B）：`379c133a11f870f0276846418f91ba70348bc3e54c66611cd87470c90a10e4ef`
- 元数据：`bin/BUILD.txt`（version=0.8.1-custom.5，commit=c724cb775e619949af029aa9637b80e872522ce5，working_tree=clean，build_date=2026-12-23T13:36:00Z，43 commits 说明）、`SELF-USE-BUILD.txt`、`README-CUSTOM.txt`、`bin/SHA256SUMS.txt`（39 行，`sha256sum -c` 39/39 OK，不含用户自备 DLSS 模型）。
- 构建耗时：v3 1m44s、znver5 1m44s、launcher 20.18s。暂存 `F:\DSH\port_work\staging-custom5\`。
- 中间构建（19:59 / 20:08 / 21:12 / 21:23）已被最终版覆盖；`D:\GTA6\LMB-v0.8.1-custom.4` 保留为旧构建回退。
- Release（prerelease）：https://github.com/lingogogogo/larp-more-better/releases/tag/v0.8.1-custom.5
  - `LarpMoreBetter-0.8.1-custom.5.zip`（222,096,580 B，SHA-256 `8cd86e8cf7ce34d13e360afe3c9e2afaea0f66af3b66a28016390428dbc215b4`）
  - `LarpMoreBetter-0.8.1-custom.5.SHA256SUMS.txt`（SHA-256 `611f56feee41ceb6c3fe8b6181d789ff16c237d4a0da6d28b5add1e6216b3634`）

七、未合并 / 跳过的上游 PR
----------------------------------------------------------------

- **#683**（voiceovarian1-max，NVIDIA 灯/TV 块状阴影修复，5 commits + 约 2433 行）：按用户意见观望作者近期 0.8.2。
- **#686**（多手柄跟随）：与 #685 在 `gameinput.rs` 的 Hub 字段/static/测试冲突未解，未合。
- **#687**（PS / mute 快捷键可选）：新功能，未合。
- **#608**（纯测试）：未合。
- **#590**（大体积 launcher/F10 额外本地化，约 4708 行）：与已有 #509 + 本地汉化重叠冲突大，跳过。
- **#593**（Linux launcher 文档）、**#628**（AMD RX 6000 专用）、**#639 / #642(draft) / #645(draft) / #695 / #704**（DLSS 5 相关，本 fork 搁置）、**#690–#693**（Wine）、**#551 / #580**（Wine）、**#553**（bench 用 weather 路由）、**#579**（DS4 v2 蓝牙扬声器/警电台新功能）等跳过。
