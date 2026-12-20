# KaKa UI strings (zh). Placeholders: { $name }. Converted from the Flutter ARB files.

title = KaKa 启动器
launch = 启动
storageBlocked = 无法加载 { $files }。已禁止写入这些文件。请检查文件和权限，然后重新启动 KaKa。
libraryEmpty =
    还没有修改器。
    点击 + 为你的游戏添加修改器 (.exe)。
addTrainer = 添加修改器
editTrainer = 编辑修改器
edit = 编辑
gameName = 游戏名称
trainerFile = 修改器 (.exe)
gameCover = 封面图片（可选）
steamAppId = Steam AppID（可选）
steamAppIdHelp = 仅在同时运行多个游戏时需要：用于选择正确的游戏。
select = 选择
change = 更改
save = 保存
reviewSummary = 查看摘要
summaryPrivacy = 仅复制下方这一行，不包含名称、路径、ID 或日志。不会发送任何内容。剪贴板管理器可能会保留副本。
copySummary = 复制摘要
cancel = 取消
remove = 移除
removeTrainerConfirm =
    从库中移除 "{ $name }"？

    修改器文件本身不会被删除。
trainerAdded = 修改器已添加
trainerUpdated = 修改器已更新
trainerRequired = 请选择修改器文件 (.exe)。
nameRequired = 请输入游戏名称。
invalidAppId = Steam AppID 必须是正整数。
setting = 设置
language = 语言
steamPath = Steam 路径
steamPathAuto = 自动检测
set = 设置
reset = 重置
steamPathSet = Steam 路径设置成功
cheatEnginePath = Cheat Engine (cheatengine-x86_64.exe)
cheatEngineUnset = 尚未设置：保存第一个带表的条目时会自动设置
cheatEngineSet = Cheat Engine 设置成功
cheatEngineWrongFile = 请从 Cheat Engine 文件夹中选择 cheatengine-x86_64.exe（不要选“Cheat Engine.exe”）。
ok = 确定
launchFail = 启动失败
launched = 修改器已启动：{ $name }
trainerPathNotFound =
    未找到修改器文件。

    路径：{ $trainerPath }
gameNotRunning =
    未找到正在运行的 Proton 游戏。

    请先启动游戏（Steam、Heroic、Lutris 或其他 Proton 启动器），再启动修改器。
searchLibrary = 游戏名称或 AppID
noMatches = 未找到匹配的修改器
checkSetup = 检查配置
setupReady =
    游戏：{ $game }
    前缀：{ $prefix }
    Proton：{ $proton }

    已找到启动所需的文件，未启动任何程序。此检查无法确认游戏版本兼容性。
setupBlocked = 配置需要调整
wrongGame =
    AppID 为 { $expected } 的游戏未运行。

    已检测到：
    { $games }

    请启动目标游戏，或在“编辑”中检查 Steam AppID。
ambiguousGame = 有 { $count } 个正在使用的 Proton 前缀与 AppID { $expected } 匹配。请关闭其他实例后重新检查。
conflictingAppIds = 同一 Proton 前缀中的进程报告了不同的 AppID。请关闭使用该前缀的游戏，然后仅重新启动目标游戏。
multipleGamesRunning =
    有多个 Proton 游戏正在运行：

    { $games }

    请为该修改器设置 Steam AppID 以选择其中一个。
gameStarting =
    游戏仍在启动中（其 Proton 前缀尚未就绪）。

    请几秒后再试。
protonPathNotFound =
    未找到该游戏的 Proton 安装。

    前缀：{ $prefix }
trainerExited =
    修改器立即退出（退出码 { $code }）。

    { $output }

    完整日志：{ $logPath }
sourceCode = 源代码
basedOn = 基于 LaLa
openLog = 打开日志
trainerLogs = 修改器日志
openFolder = 打开文件夹
resetTrainerData = 重置修改器数据
resetTrainerDataConfirm =
    适用于提示 "previous trainer instance did not exit properly" 的 FLiNG 修改器。

    请先关闭游戏和修改器。KaKa 将删除游戏前缀中的 FLiNGTrainer 文件夹并清空 Temp 文件夹：

    { $paths }

    不会改动其他内容。
resetTrainerDataDone = 已重置修改器数据（移除 { $count } 项）
prefixInUse = 该前缀中仍有游戏或修改器在运行。请先关闭后重试。
cleanupOutsidePrefix = 未重置：此前缀的 AppData 文件夹指向前缀之外。
running = 运行中
stop = 停止
trainerAlreadyRunning = { $name } 已在运行。
trainerStopped = 修改器已停止：{ $name }
trainerStopFailed = { $name } 尚未退出。请在它自己的窗口中关闭。
useRunningGame = 使用正在运行的游戏
chooseGame = 选择游戏
quit = 退出
about = 关于 KaKa
aboutDescription = 在运行中游戏的 Proton 前缀里启动你自己的 Windows 修改器和 Cheat Engine 表。KaKa 在 Linux 上离线运行，不下载修改器，也不收集遥测数据。
moreActions = 更多操作
cheatTable = Cheat Engine 表（.CT，可选）
cheatTableHelp = 要使用表，请选择 Cheat Engine 的 cheatengine-x86_64.exe 作为修改器：KaKa 会用它打开该表。表中可能包含以你的用户权限运行的 Lua 和自动汇编脚本，请只使用你信任的表。
tableNotFound =
    未找到作弊表，或不是 .CT 文件。

    路径：{ $tablePath }
tableNeedsCheatEngine = 表只能配合 Cheat Engine 使用：请从 Cheat Engine 文件夹中选择 cheatengine-x86_64.exe 作为修改器（不要选“Cheat Engine.exe”，它只会启动前者然后退出）。
tableStats = { $addresses } 个数值 · { $scripts } 个脚本 · { $groups } 个分组
tableHasScripts = 此表包含 { $count } 个脚本。Cheat Engine 会以你的用户权限运行它们；Wine 不是沙盒。
tableParseFailed = 无法读取该表：{ $error }
tableCompanion = KaKa 作弊面板
tableCompanionHelp = 让 Cheat Engine 自动附加到游戏，并可在 KaKa 中开关表中的作弊项。每次启动时 Cheat Engine 会询问是否运行 KaKa 的伴随脚本。
cheats = 作弊
searchCheats = 搜索作弊项
noMatchingCheats = 未找到匹配的作弊项
activeOnly = 仅显示已启用
favourites = 收藏
favouriteRow = 收藏 { $name }
noFavourites = 暂无收藏
missingFavourites = 不可用的收藏：{ $names }
ambiguousFavourite = 此路径下有同名同类型的条目，无法唯一标记收藏。
favouritesError = 无法读取或保存收藏。请检查 favourites.json。
expandAll = 全部展开
collapseAll = 全部折叠
activeCount = { $count} 个已启用
noActiveCheats = 没有已启用的作弊项
emptyCheats = 此表没有条目
inactiveCheatPath = 脚本未启用。匹配项：{ $path }
invalidCheatTree = 此表包含无效分组或重复条目。
cheatsWaiting = 正在等待 Cheat Engine。当它询问是否运行 Lua 脚本时，请允许以“KAKA =”开头的那个：那是 KaKa 的伴随脚本。
cheatsHistoryInvalid = 命令文件不完整或无效。请停止 Cheat Engine，然后从 KaKa 重新启动此表。
cheatsDisconnected = 与 Cheat Engine 的连接已断开。重新连接前，控件将保持禁用状态。
cheatsNotAttached = Cheat Engine 未附加到游戏。请在 Cheat Engine 中选择游戏进程。
attachedTo = 已附加到 { $process }
freeze = 锁定
setValue = 新数值
cheatFailed = { $name }：{ $error }
