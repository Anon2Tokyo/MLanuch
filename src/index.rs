use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::model::{Entry, EntryKind, LaunchTarget, SystemAction};

/// Builds the full in-memory index: built-in settings + system actions + Start Menu apps.
pub fn build_index() -> Vec<Entry> {
    let mut entries = Vec::with_capacity(256);
    entries.extend(builtin_settings());
    entries.extend(builtin_actions());
    entries.extend(scan_start_menu_apps());
    entries
}

pub fn builtin_settings() -> Vec<Entry> {
    let items: &[(&str, &str, &str, &str, Option<&str>)] = &[
        ("set:home", "Windows 设置", "系统设置主页", "settings xitong shezhi", Some("ms-settings:")),
        ("set:bluetooth", "蓝牙和其他设备", "蓝牙、鼠标、键盘、外设", "bluetooth devices waishe", Some("ms-settings:bluetooth")),
        ("set:display", "显示设置", "分辨率、缩放、刷新率、多显示器", "display monitor resolution refresh", Some("ms-settings:display")),
        ("set:sound", "声音设置", "输出输入设备、音量合成器", "sound audio volume speaker mic", Some("ms-settings:sound")),
        ("set:network", "网络和 Internet", "Wi-Fi、以太网、状态", "network internet wifi ethernet", Some("ms-settings:network-status")),
        ("set:proxy", "代理设置", "系统代理、PAC 脚本", "proxy daili vpn http", Some("ms-settings:network-proxy")),
        ("set:wifi", "WLAN / Wi-Fi 设置", "无线网络连接管理", "wifi wlan wireless", Some("ms-settings:network-wifi")),
        ("set:vpn", "VPN 设置", "虚拟专用网络配置", "vpn", Some("ms-settings:network-vpn")),
        ("set:apps", "已安装的应用", "卸载软件、应用管理", "apps installed uninstall software", Some("ms-settings:appsfeatures")),
        ("set:startup", "启动应用", "开机自启软件管理", "startup boot kaiji ziqi", Some("ms-settings:startupapps")),
        ("set:defaultapps", "默认应用", "默认浏览器与文件打开方式", "default apps browser", Some("ms-settings:defaultapps")),
        ("set:power", "电源和电池", "性能模式、睡眠与熄屏时间", "power battery sleep performance", Some("ms-settings:powersleep")),
        ("set:storage", "存储空间", "磁盘清理与空间分析", "storage disk cleanup", Some("ms-settings:storagesense")),
        ("set:update", "Windows 更新", "检查系统更新与补丁", "windows update patch", Some("ms-settings:windowsupdate")),
        ("set:defender", "Windows 安全中心", "病毒防护、防火墙", "security defender antivirus firewall", Some("ms-settings:windowsdefender")),
        ("set:personalize", "个性化与壁纸", "主题、壁纸、任务栏、颜色", "personalization theme wallpaper dark", Some("ms-settings:personalization")),
        ("set:taskbar", "任务栏设置", "任务栏对齐、小组件、系统托盘", "taskbar renwulan", Some("ms-settings:taskbar")),
        ("set:language", "语言和输入法", "系统语言、中文输入法、键盘", "language keyboard ime", Some("ms-settings:regionlanguage")),
        ("set:time", "日期和时间", "时区与网络时间同步", "date time clock timezone", Some("ms-settings:dateandtime")),
        ("set:clipboard", "剪贴板设置", "剪贴板历史记录开关", "clipboard copy paste", Some("ms-settings:clipboard")),
        ("set:notifications", "通知设置", "系统与应用通知管理", "notifications alerts", Some("ms-settings:notifications")),
        ("set:about", "关于此电脑", "CPU、内存、系统版本信息", "about system info specs", Some("ms-settings:about")),
        ("set:privacy", "隐私和安全性", "相机、麦克风、定位权限", "privacy security permission", Some("ms-settings:privacy")),
        ("set:developers", "开发者选项", "开发者模式、终端设置", "developer mode dev", Some("ms-settings:developers")),
        ("set:mobile", "移动设备 / 手机连接", "管理手机连接与跨设备访问", "mobile phone link crossdevice", Some("ms-settings:mobile-devices")),
        ("set:taskmgr", "任务管理器", "查看进程 CPU 与内存占用", "taskmgr task manager process", Some("taskmgr.exe")),
        ("set:services", "服务 (services.msc)", "管理系统后台服务与启动项", "services msc background", Some("services.msc")),
        ("set:control", "控制面板", "经典 Windows 控制面板", "control panel kongzhimianban", Some("control.exe")),
        ("set:devmgmt", "设备管理器", "查看硬件驱动与设备状态", "device manager driver devmgmt", Some("devmgmt.msc")),
        ("set:diskmgmt", "磁盘管理", "分区、盘符与硬盘管理", "disk management partition", Some("diskmgmt.msc")),
        ("set:regedit", "注册表编辑器", "Windows 注册表", "regedit registry", Some("regedit.exe")),
        ("set:env", "环境变量", "编辑系统与用户环境变量", "environment variables path env", Some("rundll32.exe")),
        ("set:cmd", "命令提示符 (CMD)", "打开 cmd.exe", "cmd command prompt terminal", Some("cmd.exe")),
        ("set:powershell", "Windows PowerShell", "打开 PowerShell 终端", "powershell ps terminal", Some("powershell.exe")),
    ];

    items
        .iter()
        .map(|&(id, title, subtitle, keywords, path_opt)| {
            let (path, args) = if id == "set:env" {
                (
                    "rundll32.exe".to_string(),
                    Some("sysdm.cpl,EditEnvironmentVariables".to_string()),
                )
            } else {
                (path_opt.unwrap_or("ms-settings:").to_string(), None)
            };
            Entry::new(
                id,
                title,
                subtitle,
                keywords,
                EntryKind::Setting,
                LaunchTarget::ShellPath { path, args },
            )
        })
        .collect()
}

pub fn builtin_actions() -> Vec<Entry> {
    vec![
        Entry::new(
            "act:lock",
            "锁定电脑",
            "立即锁屏 (Lock Workstation)",
            "lock suoping screen",
            EntryKind::Action,
            LaunchTarget::Action(SystemAction::Lock),
        ),
        Entry::new(
            "act:sleep",
            "睡眠",
            "让电脑进入睡眠状态",
            "sleep suspend xiumian shuimian",
            EntryKind::Action,
            LaunchTarget::Action(SystemAction::Sleep),
        ),
        Entry::new(
            "act:restart",
            "重启电脑",
            "立即重新启动 Windows",
            "restart reboot chongqi",
            EntryKind::Action,
            LaunchTarget::Action(SystemAction::Restart),
        ),
        Entry::new(
            "act:shutdown",
            "关机",
            "立即关闭电脑",
            "shutdown poweroff guanji",
            EntryKind::Action,
            LaunchTarget::Action(SystemAction::Shutdown),
        ),
        Entry::new(
            "act:reload",
            "刷新软件索引",
            "重新扫描开始菜单应用程序",
            "reload refresh rescan shuaxin",
            EntryKind::Action,
            LaunchTarget::Action(SystemAction::Reload),
        ),
        Entry::new(
            "act:exit",
            "退出 MLanuch",
            "彻底关闭 MLanuch 启动器进程",
            "exit quit close tuichu",
            EntryKind::Action,
            LaunchTarget::Action(SystemAction::Exit),
        ),
    ]
}

fn scan_start_menu_apps() -> Vec<Entry> {
    let mut dirs = Vec::new();
    if let Ok(pd) = std::env::var("ProgramData") {
        dirs.push(
            PathBuf::from(pd)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs"),
        );
    }
    if let Ok(ad) = std::env::var("APPDATA") {
        dirs.push(
            PathBuf::from(ad)
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs"),
        );
    }

    let mut seen = HashSet::new();
    let mut apps = Vec::new();
    for dir in dirs {
        scan_dir_recursive(&dir, 0, &mut seen, &mut apps);
    }
    apps.sort_by(|a, b| a.title_lower.cmp(&b.title_lower));
    apps
}

fn scan_dir_recursive(
    dir: &Path,
    depth: usize,
    seen: &mut HashSet<String>,
    out: &mut Vec<Entry>,
) {
    if depth > 4 {
        return;
    }
    let Ok(read_dir) = fs::read_dir(dir) else {
        return;
    };
    for item in read_dir.flatten() {
        let path = item.path();
        if path.is_dir() {
            scan_dir_recursive(&path, depth + 1, seen, out);
            continue;
        }
        let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };
        let ext_lower = ext.to_ascii_lowercase();
        if ext_lower != "lnk" && ext_lower != "exe" && ext_lower != "url" {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if is_noise_shortcut(stem) {
            continue;
        }
        let key = stem.to_lowercase();
        if !seen.insert(key.clone()) {
            continue;
        }
        let parent_hint = path
            .parent()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or("应用程序");
        let full_path = path.to_string_lossy().to_string();
        out.push(Entry::new(
            format!("app:{}", key),
            stem,
            parent_hint,
            parent_hint,
            EntryKind::App,
            LaunchTarget::ShellPath {
                path: full_path,
                args: None,
            },
        ));
    }
}

pub fn is_noise_shortcut(name: &str) -> bool {
    let lower = name.to_lowercase();
    const NOISE: &[&str] = &[
        "uninstall",
        "卸载",
        "readme",
        "license",
        "help",
        "帮助",
        "manual",
        "documentation",
        "website",
        "visit ",
        "release notes",
        "update ",
    ];
    NOISE.iter().any(|kw| lower.contains(kw))
}

fn usage_file_path() -> Option<PathBuf> {
    std::env::var("APPDATA")
        .ok()
        .map(|ad| PathBuf::from(ad).join("MLanuch").join("usage.tsv"))
}

pub fn load_usage() -> HashMap<String, u32> {
    let mut map = HashMap::new();
    let Some(path) = usage_file_path() else {
        return map;
    };
    let Ok(content) = fs::read_to_string(path) else {
        return map;
    };
    for line in content.lines() {
        if let Some((k, v)) = line.split_once('\t') {
            if let Ok(count) = v.trim().parse::<u32>() {
                map.insert(k.to_string(), count);
            }
        }
    }
    map
}

pub fn save_usage(map: &HashMap<String, u32>) {
    let Some(path) = usage_file_path() else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let mut out = String::with_capacity(map.len() * 24);
    for (k, v) in map {
        out.push_str(k);
        out.push('\t');
        out.push_str(&v.to_string());
        out.push('\n');
    }
    let _ = fs::write(path, out);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_filter_works() {
        assert!(is_noise_shortcut("Uninstall MyApp"));
        assert!(is_noise_shortcut("卸载微信"));
        assert!(is_noise_shortcut("Python 3.12 Manuals"));
        assert!(!is_noise_shortcut("Google Chrome"));
        assert!(!is_noise_shortcut("Visual Studio Code"));
    }

    #[test]
    fn builtin_settings_and_actions_valid() {
        let settings = builtin_settings();
        let actions = builtin_actions();
        assert!(settings.len() >= 30);
        assert_eq!(actions.len(), 6);
        let mut ids = HashSet::new();
        for e in settings.iter().chain(actions.iter()) {
            assert!(ids.insert(e.id.clone()), "duplicate id: {}", e.id);
            assert!(!e.title.is_empty());
        }
    }
}
