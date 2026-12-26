// Legacy lock-screen adapter. Validate every QML anchor before touching PAM.
use anyhow::{Result, ensure};
use std::{env, fs, path::PathBuf};
fn replace(text: &mut String, old: &str, new: &str, label: &str, marker: &str) -> Result<()> {
    if (!marker.is_empty() && text.contains(marker)) || text.contains(new) {
        return Ok(());
    }
    ensure!(text.contains(old), "Unknown lock-screen revision: {label}");
    *text = text.replacen(old, new, 1);
    Ok(())
}
fn patch_sddm_shim(mut text: String) -> Result<String> {
    if !text.contains(r###"property int fpFailureCount:"###) {
        replace(
            &mut text,
            r###"    property int fpFastFails: 0              // consecutive instant (claim-held) failures"###,
            r###"    property int fpFastFails: 0              // consecutive instant (claim-held) failures
    property int fpFailureCount: 0           // consecutive face recognition failures
    property real fpPausedTs: 0              // ms epoch when face recognition paused"###,
            r###"SddmShim fpFailureCount property"###,
            "",
        )?;
    } else {
        if !text.contains(r###"property real fpPausedTs:"###) {
            replace(
                &mut text,
                r###"    property int fpFailureCount: 0           // consecutive face recognition failures"###,
                r###"    property int fpFailureCount: 0           // consecutive face recognition failures
    property real fpPausedTs: 0              // ms epoch when face recognition paused"###,
                r###"SddmShim fpPausedTs property"###,
                "",
            )?;
        }
    }
    if !text.contains(r###"shim.fpFailureCount = 0;"###) {
        replace(
            &mut text,
            r###"            shim.fpFastFails = 0;
            shim.fpUnavailable = false;
            shim.fpBackoffMs = 5000;"###,
            r###"            shim.fpFastFails = 0;
            shim.fpFailureCount = 0;
            shim.fpPausedTs = 0;
            shim.fpUnavailable = false;
            shim.fpBackoffMs = 5000;"###,
            r###"SddmShim fpWakeSettle reset"###,
            "",
        )?;
        replace(
            &mut text,
            r###"        shim.fpFastFails = 0;
        shim.fpUnavailable = false;"###,
            r###"        shim.fpFastFails = 0;
        shim.fpFailureCount = 0;
        shim.fpPausedTs = 0;
        shim.fpUnavailable = false;"###,
            r###"SddmShim resetAuth reset"###,
            "",
        )?;
    } else {
        replace(
            &mut text,
            r###"            shim.fpFastFails = 0;
            shim.fpFailureCount = 0;
            shim.fpUnavailable = false;"###,
            r###"            shim.fpFastFails = 0;
            shim.fpFailureCount = 0;
            shim.fpPausedTs = 0;
            shim.fpUnavailable = false;"###,
            r###"SddmShim fpWakeSettle fpPausedTs reset"###,
            "",
        )?;
        replace(
            &mut text,
            r###"        shim.fpFastFails = 0;
        shim.fpFailureCount = 0;
        shim.fpUnavailable = false;"###,
            r###"        shim.fpFastFails = 0;
        shim.fpFailureCount = 0;
        shim.fpPausedTs = 0;
        shim.fpUnavailable = false;"###,
            r###"SddmShim resetAuth fpPausedTs reset"###,
            "",
        )?;
    }
    let old_sleep_dbus = r###"        command: [
            "dbus-monitor", "--system", "type='signal',sender='org.freedesktop.login1'," +
            "path='/org/freedesktop/login1',interface='org.freedesktop.login1.Manager'," +
            "member='PrepareForSleep'"
        ]
        stdout: SplitParser {
            onRead: (line) => {
                if (line.indexOf("boolean true") >= 0)
                    shim.applySleep(true);
                else if (line.indexOf("boolean false") >= 0)
                    shim.applySleep(false);
            }
        }"###;
    let new_sleep_gdbus = r###"        command: [
            "gdbus", "monitor", "--system", "--dest", "org.freedesktop.login1",
            "--object-path", "/org/freedesktop/login1"
        ]
        stdout: SplitParser {
            onRead: (line) => {
                if (line.indexOf("PrepareForSleep (true") >= 0)
                    shim.applySleep(true);
                else if (line.indexOf("PrepareForSleep (false") >= 0)
                    shim.applySleep(false);
            }
        }"###;
    replace(
        &mut text,
        old_sleep_dbus,
        new_sleep_gdbus,
        r###"SddmShim sleepWatchProc gdbus monitor"###,
        r###"PrepareForSleep (false"###,
    )?;
    replace(
        &mut text,
        r###"        command: ["bash", "-c", "pkill -u \"$USER\" -x fprintd-verify 2>/dev/null; sleep 0.2"]"###,
        r###"        command: ["bash", "-c", "if [ -x /usr/bin/howdy ] || [ -f /etc/howdy/config.ini ]; then exit 0; fi; pkill -u \"$USER\" -x fprintd-verify 2>/dev/null; sleep 0.2"]"###,
        r###"SddmShim armPrepProc"###,
        r###"if [ -x /usr/bin/howdy ]"###,
    )?;
    if !text.contains(r###"function retryFaceAuth()"###) {
        replace(
            &mut text,
            r###"        property bool fingerprintUnlock: shim.fingerprintUnlock

        // login()"###,
            r###"        property bool fingerprintUnlock: shim.fingerprintUnlock

        function retryFaceAuth() {
            shim.fpFailureCount = 0;
            shim.fpFastFails = 0;
            shim.fpPausedTs = 0;
            shim.fpUnavailable = false;
            shim.fingerprintState = "idle";
            if (pamFp.active)
                pamFp.abort();
            rearmTimer.stop();
            fpProbeTimer.stop();
            if (!pamFp.active)
                shim.armFingerprintNow();
            else
                rearmTimer.restart();
        }

        // login()"###,
            r###"SddmShim retryFaceAuth"###,
            "",
        )?;
    } else {
        if !text.contains(
            r###"shim.fpPausedTs = 0;
            shim.fpUnavailable = false;
            shim.fingerprintState = "idle";"###,
        ) {
            replace(
                &mut text,
                r###"        function retryFaceAuth() {
            shim.fpFailureCount = 0;
            shim.fpFastFails = 0;
            shim.fpUnavailable = false;"###,
                r###"        function retryFaceAuth() {
            shim.fpFailureCount = 0;
            shim.fpFastFails = 0;
            shim.fpPausedTs = 0;
            shim.fpUnavailable = false;"###,
                r###"SddmShim retryFaceAuth fpPausedTs"###,
                "",
            )?;
        }
    }
    replace(
        &mut text,
        r###"        command: ["fprintd-list", Quickshell.env("USER") || "traveler"]"###,
        r###"        command: [
            "bash", "-c",
            "if [ -x /usr/bin/howdy ] || [ -f /etc/howdy/config.ini ]; then printf 'found howdy\\n- #0: default\\n'; else fprintd-list \"${USER:-$(id -un)}\"; fi"
        ]"###,
        r###"SddmShim fpListProc"###,
        r###"found howdy"###,
    )?;
    replace(
        &mut text,
        r###"        onCompleted: (result) => {
            if (shim.unlocked || shim.fpAsleep || shim.fpCancelled)
                return;"###,
        r###"        onCompleted: (result) => {
            if (shim.unlocked || shim.fpAsleep || shim.fpCancelled || result === PamResult.Error)
                return;"###,
        r###"SddmShim pamFp onCompleted guard"###,
        r###"shim.fpCancelled || result === PamResult.Error"###,
    )?;
    let old_note_fp = r###"    function noteFpFailure() {
        if (!shim.armWhenReady || shim.unlocked || shim.fpCancelled || shim.fpAsleep)
            return;
        var instant = shim.fpArmTs > 0 && (Date.now() - shim.fpArmTs) < shim.fpInstantFailMs;
        if (instant && shim.fpWakeTs > 0 && (Date.now() - shim.fpWakeTs) < shim.fpWakeGraceMs) {
            // the sensor is still waking: retry without a red scan or a count
            rearmTimer.restart();
            return;
        }
        if (!instant) {
            shim.fpFastFails = 0;
            shim.fingerprintState = "fail";
            rearmTimer.restart();
            return;
        }
        shim.fpFastFails++;
        if (shim.fpFastFails < 3) {
            // A couple of instant refusals can be a device still settling after
            // resume; give it the normal 1s before concluding it is held.
            shim.fingerprintState = "fail";
            rearmTimer.restart();
            return;
        }
        shim.fpUnavailable = true;
        shim.fingerprintState = "unavailable";
        console.warn("[fp] sensor claim held; parking fingerprint, backing off", shim.fpBackoffMs, "ms");
        fpProbeTimer.restart();
    }"###;
    let new_note_fp = r###"    function wakeFaceAuth() {
        if (!shim.fpUnavailable || !shim.armWhenReady || !shim.loginSessionActive ||
                shim.unlocked || shim.fpAsleep || shim.fpCancelled || !shim.fingerprintReady)
            return false;
        if (shim.fpPausedTs > 0 && (Date.now() - shim.fpPausedTs) < 2000)
            return false;
        shim.sddm.retryFaceAuth();
        return true;
    }

    // After 2 face scan failures, park biometric auth so password entry is prioritized.
    function noteFpFailure() {
        if (!shim.armWhenReady || shim.unlocked || shim.fpCancelled || shim.fpAsleep)
            return;
        var instant = shim.fpArmTs > 0 && (Date.now() - shim.fpArmTs) < shim.fpInstantFailMs;
        if (instant && shim.fpWakeTs > 0 && (Date.now() - shim.fpWakeTs) < shim.fpWakeGraceMs) {
            rearmTimer.restart();
            return;
        }
        shim.fpFailureCount++;
        if (shim.fpFailureCount >= 2) {
            shim.fpUnavailable = true;
            shim.fpPausedTs = Date.now();
            shim.fingerprintState = "unavailable";
            console.warn("[fp] face recognition failed twice; parking camera to prioritize password");
            return;
        }
        shim.fingerprintState = "fail";
        rearmTimer.restart();
    }"###;
    if !text.contains(r###"function wakeFaceAuth()"###) {
        if text.contains(old_note_fp) {
            text = text.replacen(old_note_fp, new_note_fp, 1);
        } else {
            let prev_note_fp = r###"    // After 2 face scan failures, park biometric auth so password entry is prioritized.
    function noteFpFailure() {
        if (!shim.armWhenReady || shim.unlocked || shim.fpCancelled || shim.fpAsleep)
            return;
        var instant = shim.fpArmTs > 0 && (Date.now() - shim.fpArmTs) < shim.fpInstantFailMs;
        if (instant && shim.fpWakeTs > 0 && (Date.now() - shim.fpWakeTs) < shim.fpWakeGraceMs) {
            rearmTimer.restart();
            return;
        }
        shim.fpFailureCount++;
        if (shim.fpFailureCount >= 2) {
            shim.fpUnavailable = true;
            shim.fingerprintState = "unavailable";
            console.warn("[fp] face recognition failed twice; parking camera to prioritize password");
            return;
        }
        shim.fingerprintState = "fail";
        rearmTimer.restart();
    }"###;
            replace(
                &mut text,
                prev_note_fp,
                new_note_fp,
                r###"SddmShim noteFpFailure upgrade"###,
                "",
            )?;
        }
    }
    Ok(text)
}
fn patch_fingerprint_scan(mut text: String) -> Result<String> {
    let old_ridges = r###"    // a stroked fingerprint (9 Lucide ridges in a 24x24 box), scaled to fit and
    // coloured by `col`. Vector, so it stays crisp at any sensor size.
    component Ridges: Shape {
        id: sh
        property color col: "white"
        property real k: width / 24
        antialiasing: true
        transform: Scale { xScale: sh.k; yScale: sh.k }
        ShapePath {
            strokeColor: sh.col
            fillColor: "transparent"
            strokeWidth: 2 / sh.k
            capStyle: ShapePath.RoundCap
            joinStyle: ShapePath.RoundJoin
            PathSvg { path: "M12 10a2 2 0 0 0-2 2c0 1.02-.1 2.51-.26 4" }
            PathSvg { path: "M14 13.12c0 2.38 0 6.38-1 8.88" }
            PathSvg { path: "M17.29 21.02c.12-.6.43-2.3.5-3.02" }
            PathSvg { path: "M2 12a10 10 0 0 1 18-6" }
            PathSvg { path: "M2 16h.01" }
            PathSvg { path: "M21.8 16c.2-2 .131-5.354 0-6" }
            PathSvg { path: "M5 19.5C5.5 18 6 15 6 12a6 6 0 0 1 .34-2" }
            PathSvg { path: "M8.65 22c.21-.66.45-1.32.57-2" }
            PathSvg { path: "M9 6.8a6 6 0 0 1 9 5.2v2" }
        }
    }"###;
    let new_face = r###"    // iOS Face ID style glyph in a 24x24 box, scaled to fit and
    // coloured by `col`. Vector, so it stays crisp at any sensor size.
    component FaceGlyph: Shape {
        id: sh
        property color col: "white"
        property real k: width / 24
        antialiasing: true
        transform: Scale { xScale: sh.k; yScale: sh.k }
        ShapePath {
            strokeColor: sh.col
            fillColor: "transparent"
            strokeWidth: 2 / sh.k
            capStyle: ShapePath.RoundCap
            joinStyle: ShapePath.RoundJoin
            // Face outline brackets
            PathSvg { path: "M3 8V6a3 3 0 0 1 3-3h2" }
            PathSvg { path: "M16 3h2a3 3 0 0 1 3 3v2" }
            PathSvg { path: "M21 16v2a3 3 0 0 1-3 3h-2" }
            PathSvg { path: "M8 21H6a3 3 0 0 1-3-3v-2" }
            // Eyes
            PathSvg { path: "M9 9.5v2" }
            PathSvg { path: "M15 9.5v2" }
            // Nose
            PathSvg { path: "M12 10.5v2.2a0.8 0.8 0 0 0 0.8 0.8" }
            // Smile
            PathSvg { path: "M8.5 16.2a4.5 4.5 0 0 0 7 0" }
        }
    }

    component Ridges: FaceGlyph {}"###;
    replace(
        &mut text,
        old_ridges,
        new_face,
        r###"FingerprintScan FaceGlyph"###,
        r###"component FaceGlyph:"###,
    )?;
    replace(
        &mut text,
        r###"width: root.sizePx * 0.56"###,
        r###"width: root.sizePx * 0.58"###,
        r###"FingerprintScan sizePx"###,
        "",
    )?;
    Ok(text)
}
fn patch_lock_shell(mut text: String) -> Result<String> {
    replace(
        &mut text,
        r###"text: ov.unavailable ? I18n.tr("Fingerprint unavailable — use your password")
                    : ov.ph === "success" ? I18n.tr("Unlocked")
                    : (ov.ph === "fail" ? I18n.tr("Not recognized") : I18n.tr("Reading\u2026"))"###,
        r###"text: ov.unavailable ? I18n.tr("Face ID paused — use your password")
                    : ov.ph === "success" ? I18n.tr("Unlocked")
                    : (ov.ph === "fail" ? I18n.tr("Not recognized") : I18n.tr("Face ID\u2026"))"###,
        r###"lock_shell Face ID overlay text"###,
        r###"Face ID paused — use your password"###,
    )?;
    let old_retry_wrap = r###"                        AuthRetryInput {
                            id: authRetryInput
                            anchors.fill: parent
                            retryTarget: sddmShim
                            passwordScope: themeSurface.item
                            retryAllowed: sddmShim.authRetryInputAllowed

                            Loader {
                                id: themeSurface
                                anchors.fill: parent
                                focus: true
                                sourceComponent: shellRoot.componentActive ? contributionComponent : themeComponent
                                onLoaded: lockSurface.focusTheme()
                                // keyboards that return after a paused session never reactivate the window
                                onActiveFocusChanged: {
                                    if (!activeFocus)
                                        lockSurface.focusTheme();
                                }
                            }
                            Loader {
                                anchors.fill: parent
                                sourceComponent: fpOverlayComponent
                            }
                        }"###;
    let new_retry_wrap = r###"                        Item {
                            id: faceWakeWatcher
                            anchors.fill: parent
                            property bool motionSeen: false
                            property point lastMotionPoint: Qt.point(-1, -1)
                            Keys.priority: Keys.BeforeItem
                            Keys.onPressed: (event) => {
                                sddmShim.wakeFaceAuth()
                                event.accepted = false
                            }
                            HoverHandler {
                                onPointChanged: {
                                    const pos = point.position
                                    if (!faceWakeWatcher.motionSeen) {
                                        faceWakeWatcher.motionSeen = true
                                        faceWakeWatcher.lastMotionPoint = pos
                                        return
                                    }
                                    if (faceWakeWatcher.lastMotionPoint.x === pos.x &&
                                            faceWakeWatcher.lastMotionPoint.y === pos.y)
                                        return
                                    faceWakeWatcher.lastMotionPoint = pos
                                    sddmShim.wakeFaceAuth()
                                }
                            }
                            MouseArea {
                                anchors.fill: parent
                                z: 2147483647
                                acceptedButtons: Qt.AllButtons
                                onPressed: (mouse) => {
                                    sddmShim.wakeFaceAuth()
                                    mouse.accepted = false
                                }
                            }
                            AuthRetryInput {
                                id: authRetryInput
                                anchors.fill: parent
                                retryTarget: sddmShim
                                passwordScope: themeSurface.item
                                retryAllowed: sddmShim.authRetryInputAllowed

                                Loader {
                                    id: themeSurface
                                    anchors.fill: parent
                                    focus: true
                                    sourceComponent: shellRoot.componentActive ? contributionComponent : themeComponent
                                    onLoaded: lockSurface.focusTheme()
                                    // keyboards that return after a paused session never reactivate the window
                                    onActiveFocusChanged: {
                                        if (!activeFocus)
                                            lockSurface.focusTheme();
                                    }
                                }
                                Loader {
                                    anchors.fill: parent
                                    sourceComponent: fpOverlayComponent
                                }
                            }
                        }"###;
    replace(
        &mut text,
        old_retry_wrap,
        new_retry_wrap,
        r###"lock_shell faceWakeWatcher"###,
        r###"id: faceWakeWatcher"###,
    )?;
    Ok(text)
}
fn patch_orbital_theme(mut text: String) -> Result<String> {
    let old_hint = r###"    readonly property string fpHintText: {
        if (root.fpState === "success") return I18n.tr("ACCESS GRANTED ✦")
        if (root.fpState === "fail")    return I18n.tr("SCAN DENIED ✦ TYPE YOUR KEY")
        if (root.fpState === "scanning") return I18n.tr("SENSOR ACTIVE ✦ TOUCH OR TYPE")
        return I18n.tr("TOUCH SENSOR ✦ TO UNLOCK")
    }"###;
    let new_hint = r###"    readonly property string fpHintText: {
        if (root.fpState === "success") return I18n.tr("ACCESS GRANTED ✦")
        if (root.fpState === "fail")    return I18n.tr("SCAN MISSED ✦ DOUBLE SPACE TO SCAN")
        if (root.fpState === "unavailable") return I18n.tr("FACE PAUSED ✦ DOUBLE SPACE TO RETRY")
        if (root.fpState === "scanning") return I18n.tr("LOOK AT CAMERA ✦ OR TYPE PASSWORD")
        return I18n.tr("DOUBLE SPACE ✦ TO SCAN FACE")
    }"###;
    replace(
        &mut text,
        old_hint,
        new_hint,
        r###"orbital fpHintText"###,
        r###"DOUBLE SPACE ✦ TO SCAN FACE"###,
    )?;
    let old_input = r###"                    Keys.onReturnPressed: (event) => { event.accepted = passInput.text.length > 0; startLoginSequence() }"###;
    let new_input = r###"                    property real lastSpacePress: 0
                    Keys.onReturnPressed: (event) => { event.accepted = passInput.text.length > 0; startLoginSequence() }
                    Keys.onPressed: (event) => {
                        if (event.key === Qt.Key_Space) {
                            var now = Date.now()
                            if (now - lastSpacePress < 600) {
                                event.accepted = true
                                passInput.text = passInput.text.replace(/\s+$/, "")
                                lastSpacePress = 0
                                if (typeof sddm !== "undefined" && typeof sddm.retryFaceAuth === "function") {
                                    sddm.retryFaceAuth()
                                }
                                return
                            }
                            lastSpacePress = now
                        }
                    }"###;
    replace(
        &mut text,
        old_input,
        new_input,
        r###"orbital double-space retry"###,
        r###"property real lastSpacePress:"###,
    )?;
    let old_btn = r###"            Item {
                width: parent.width; height: 40 * s
                visible: !root.lockKeyPrompts || passInput.text.length > 0 || root.lockKeyButton !== ""
                Text {
                    id: loginBtn; anchors.right: parent.right; anchors.rightMargin: btnMa.containsMouse ? 25 * s : 0; text: passInput.text.length > 0 ? I18n.tr("UNLOCK") : (root.lockKeyPrompts ? root.lockKeyButton : (root.touchInfo ? I18n.tr("TOUCH KEY") : I18n.tr("TRY TOUCH ONLY"))); font.family: outfitFont.name; font.pixelSize: 11 * s; font.letterSpacing: 4 * s; font.weight: Font.Bold; color: btnMa.containsMouse ? root.mainText : root.dimText; opacity: 1.0; Behavior on anchors.rightMargin { NumberAnimation { duration: 250; easing.type: Easing.OutCubic } }
                }
                Text { text: "✦"; anchors.left: loginBtn.right; anchors.leftMargin: 8 * s; anchors.verticalCenter: loginBtn.verticalCenter; color: root.mainText; opacity: btnMa.containsMouse ? 1.0 : 0; font.pixelSize: 10 * s; Behavior on opacity { NumberAnimation { duration: 200 } } }
                MouseArea { id: btnMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { if (root.lockKeyPrompts && passInput.text.length === 0) switchKeyMode(); else startLoginSequence() } }
            }"###;
    let new_btn = r###"            Item {
                width: parent.width; height: 40 * s
                visible: !root.lockKeyPrompts || passInput.text.length > 0 || root.lockKeyButton !== "" || root.fpVisible
                Text {
                    id: loginBtn; anchors.right: parent.right; anchors.rightMargin: btnMa.containsMouse ? 25 * s : 0; text: passInput.text.length > 0 ? I18n.tr("UNLOCK") : (root.lockKeyPrompts ? (root.lockKeyButton !== "" ? root.lockKeyButton : (root.fpVisible ? I18n.tr("FACE OR PASSWORD") : "")) : (root.touchInfo ? I18n.tr("TOUCH KEY") : I18n.tr("TRY TOUCH ONLY"))); font.family: outfitFont.name; font.pixelSize: 11 * s; font.letterSpacing: 4 * s; font.weight: Font.Bold; color: btnMa.containsMouse ? root.mainText : root.dimText; opacity: 1.0; Behavior on anchors.rightMargin { NumberAnimation { duration: 250; easing.type: Easing.OutCubic } }
                }
                Text { text: "✦"; anchors.left: loginBtn.right; anchors.leftMargin: 8 * s; anchors.verticalCenter: loginBtn.verticalCenter; color: root.mainText; opacity: btnMa.containsMouse ? 1.0 : 0; font.pixelSize: 10 * s; Behavior on opacity { NumberAnimation { duration: 200 } } }
                MouseArea { id: btnMa; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: { if (root.lockKeyPrompts && passInput.text.length === 0) { if (root.lockKeyButton !== "") switchKeyMode(); else if (typeof sddm !== "undefined" && typeof sddm.retryFaceAuth === "function") sddm.retryFaceAuth(); } else startLoginSequence() } }
            }"###;
    replace(
        &mut text,
        old_btn,
        new_btn,
        r###"orbital FACE OR PASSWORD button"###,
        r###"FACE OR PASSWORD"###,
    )?;
    Ok(text)
}
fn main() -> Result<()> {
    let home = ryoku_tools::home()?;
    let data = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or(home.join(".local/share"));
    let dir = data.join("quickshell-lockscreen");
    if dir.join("assets/pam/ryoku-lock-pw-facelock").is_file()
        || !dir.is_dir()
        || !std::path::Path::new("/lib/security/pam_howdy.so").is_file()
    {
        println!("Native Ryoku support present or legacy requirements unavailable. Skipped.");
        return Ok(());
    }
    let pam = dir.join("assets/pam/ryoku-lock");
    let mut files = vec![];
    type Patch = fn(String) -> Result<String>;
    for (path, patch) in [
        (dir.join("shim/SddmShim.qml"), patch_sddm_shim as Patch),
        (dir.join("FingerprintScan.qml"), patch_fingerprint_scan),
        (dir.join("lock_shell.qml"), patch_lock_shell),
        (
            data.join("qylock/themes/clockwork/orbital/Main.qml"),
            patch_orbital_theme,
        ),
    ] {
        if path.ends_with("Main.qml") && !path.exists() {
            continue;
        }
        let old = fs::read_to_string(&path)?;
        files.push((path, old.clone(), patch(old)?));
    }
    let old = fs::read_to_string(&pam)?;
    let line = "auth        sufficient  /lib/security/pam_howdy.so";
    if !old.contains(line) {
        let re = regex::Regex::new(r"(?m)^auth\s+sufficient\s+pam_fprintd\.so.*$")?;
        ensure!(re.is_match(&old), "Missing fingerprint rule");
        let new = re.replace(&old, line).into_owned();
        files.push((pam, old, new));
    }
    for (p, old, new) in files {
        if old != new {
            ensure!(fs::read_to_string(&p)? == old, "Changed during check");
            fs::write(p, new)?;
        }
    }
    Ok(())
}
