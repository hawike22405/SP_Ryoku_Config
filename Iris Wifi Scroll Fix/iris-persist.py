#!/usr/bin/python3 -I
"""Install with sudo /usr/bin/python3 -I iris-persist.py install. No timer or shell restart."""
from pathlib import Path
import os, sys, tempfile, subprocess, hashlib, fcntl, time

target=Path("/usr/share/ryostore/subshells/iris/qml/inir/modules/iris/components/IrisNetworkList.qml")
state=Path("/var/lib/iris-wifi-scroll")
helper=state/"apply.py"
unit="iris-wifi-scroll-guard"
units=Path("/etc/systemd/system")
known={"d2f0ddf8ca2f4ffbcee2c8c9f0d8dee40a50f6f6e2f6442555dbcb19cab4be85",
       "d952c252082e01f8d731fdd2a38fd1cf3fc04892b059c3c9344f7124b9ae48e8"}
# ryostore, fix/iris-wifi-list-scroll. Only used on matching inputs.
qml=r'''pragma ComponentBehavior: Bound

import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import inir
import inir.services
import inir.modules.common
import inir.modules.common.widgets
import inir.modules.iris.style

ColumnLayout {
    id: root

    readonly property real d: IrisStyle.density
    // Its rows' corner: the plate it lies in sets it, so the rows stay concentric with that plate.
    property real rowRadius: IrisStyle.radiusTile
    readonly property real maxListHeight: Math.round(260 * root.d)
    readonly property var networks: (Network.wifiNetworks ?? []).slice()
        .sort((a, b) => (b.active ? 1 : 0) - (a.active ? 1 : 0) || b.strength - a.strength)
    spacing: 2 * root.d

    // The list lives in resident surfaces (the Control Center, the network card): it scans each time it is shown
    // and when Wi-Fi comes on, or it keeps whatever was in range when the shell started.
    function scan(): void { if (root.visible && Network.wifiEnabled) Network.rescanWifi() }
    Component.onCompleted: root.scan()
    onVisibleChanged: root.scan()
    Connections {
        target: Network
        function onWifiEnabledChanged(): void { root.scan() }
    }

    Flickable {
        id: list
        IrisScrollFeel {}
        Layout.fillWidth: true
        implicitHeight: Math.min(rows.implicitHeight, root.maxListHeight)
        contentWidth: width
        contentHeight: rows.implicitHeight
        clip: true
        flickableDirection: Flickable.VerticalFlick
        interactive: contentHeight > height
        ScrollBar.vertical: IrisScrollBar {}

        ColumnLayout {
            id: rows
            width: list.width
            spacing: 2 * root.d

            IrisText {
                visible: !Network.wifiEnabled || root.networks.length === 0
                Layout.fillWidth: true
                Layout.margins: 10 * root.d
                text: !Network.wifiEnabled ? Translation.tr("Wi-Fi is off")
                    : Network.wifiScanning ? Translation.tr("Looking for networks…")
                    : Translation.tr("No networks in range")
                role: IrisText.Meta
            }

            Repeater {
                model: Network.wifiEnabled ? root.networks : []
                ColumnLayout {
                    id: networkEntry
                    required property var modelData
                    Layout.fillWidth: true
                    spacing: 4 * root.d
                    // NetworkManager asks for the key when a secured network has none saved yet: the row opens a field for it.
                    readonly property bool asking: networkEntry.modelData.askingPassword ?? false
                    readonly property bool connecting: Network.wifiConnectTarget === networkEntry.modelData && !networkEntry.modelData.active

                    IrisButton {
                        id: networkRow
                        Layout.fillWidth: true
                        quiet: true
                        implicitHeight: Math.round(40 * root.d)
                        buttonRadius: root.rowRadius
                        // As Material does: a tap connects, and the row waits while NetworkManager works.
                        enabled: !networkEntry.connecting
                        onClicked: Network.connectToWifiNetwork(networkEntry.modelData)
                        RowLayout {
                            anchors.fill: parent
                            anchors.leftMargin: 10 * root.d
                            anchors.rightMargin: 10 * root.d
                            spacing: 10 * root.d
                            MaterialSymbol {
                                text: networkEntry.modelData.strength >= 75 ? "signal_wifi_4_bar"
                                    : networkEntry.modelData.strength >= 50 ? "network_wifi_3_bar"
                                    : networkEntry.modelData.strength >= 25 ? "network_wifi_2_bar" : "network_wifi_1_bar"
                                iconSize: Math.round(19 * root.d)
                                color: networkEntry.modelData.active ? IrisStyle.accent : IrisStyle.text
                            }
                            ColumnLayout {
                                Layout.fillWidth: true
                                spacing: -2
                                IrisText {
                                    Layout.fillWidth: true
                                    text: networkEntry.modelData.ssid
                                    elide: Text.ElideRight
                                    color: networkEntry.modelData.active ? IrisStyle.accent : IrisStyle.text
                                }
                                IrisText {
                                    Layout.fillWidth: true
                                    visible: networkEntry.modelData.active || networkEntry.connecting
                                    text: {
                                        if (networkEntry.connecting) return Translation.tr("Connecting…")
                                        if (!networkEntry.modelData.active) return ""
                                        const details = Network.accessPointDetails(networkEntry.modelData).split(" | ").join(" • ")
                                        return details.length > 0 ? Translation.tr("Connected") + " • " + details : Translation.tr("Connected")
                                    }
                                    role: IrisText.Meta
                                    elide: Text.ElideRight
                                }
                            }
                            MaterialSymbol {
                                visible: networkEntry.modelData.isSecure || networkEntry.modelData.active || networkEntry.connecting
                                text: networkEntry.modelData.active ? "check" : networkEntry.connecting ? "settings_ethernet" : "lock"
                                iconSize: Math.round((networkEntry.modelData.active ? 17 : 13) * root.d)
                                color: networkEntry.modelData.active ? IrisStyle.accent : IrisStyle.textTertiary
                            }
                        }
                    }

                    RowLayout {
                        visible: networkEntry.asking
                        Layout.fillWidth: true
                        Layout.leftMargin: 10 * root.d
                        Layout.rightMargin: 4 * root.d
                        Layout.bottomMargin: 4 * root.d
                        spacing: 6 * root.d
                        function submit(): void {
                            if (password.text.length === 0) return
                            Network.changePassword(networkEntry.modelData, password.text)
                            password.text = ""
                        }
                        IrisField {
                            id: password
                            Layout.fillWidth: true
                            implicitHeight: Math.round(34 * root.d)
                            echoMode: TextInput.Password
                            placeholderText: Translation.tr("Password")
                            font.pixelSize: IrisStyle.typeBody
                            onAccepted: parent.submit()
                            Keys.onEscapePressed: networkEntry.modelData.askingPassword = false
                            background: Rectangle {
                                radius: IrisStyle.capsule(height)
                                color: password.activeFocus ? IrisStyle.fill : IrisStyle.fillQuiet
                                border.width: password.activeFocus ? Math.max(1, Math.round(1.5 * root.d)) : 0
                                border.color: IrisStyle.tintBorder(IrisStyle.accent)
                            }
                        }
                        IrisButton {
                            implicitHeight: Math.round(34 * root.d)
                            buttonRadius: IrisStyle.capsule(height)
                            buttonRadiusPressed: IrisStyle.capsule(height)
                            colBackground: IrisStyle.fill
                            colBackgroundHover: IrisStyle.fillHover
                            text: Translation.tr("Cancel")
                            onClicked: networkEntry.modelData.askingPassword = false
                        }
                        IrisButton {
                            implicitHeight: Math.round(34 * root.d)
                            buttonRadius: IrisStyle.capsule(height)
                            buttonRadiusPressed: IrisStyle.capsule(height)
                            emphasized: true
                            text: Translation.tr("Connect")
                            onClicked: parent.submit()
                        }
                    }
                    // An open network you are on may want its login page (hotels, cafés, trains), as in Material.
                    IrisButton {
                        visible: networkEntry.modelData.active && (networkEntry.modelData.security ?? "").trim().length === 0
                        Layout.fillWidth: true
                        Layout.leftMargin: 10 * root.d
                        Layout.rightMargin: 4 * root.d
                        Layout.bottomMargin: 4 * root.d
                        implicitHeight: Math.round(34 * root.d)
                        buttonRadius: IrisStyle.capsule(height)
                        buttonRadiusPressed: IrisStyle.capsule(height)
                        colBackground: IrisStyle.fill
                        colBackgroundHover: IrisStyle.fillHover
                        text: Translation.tr("Open network portal")
                        onClicked: {
                            Network.openPublicWifiPortal()
                            GlobalStates.controlPanelOpen = false
                        }
                    }
                    // The field takes the keys the moment it appears, so the key can be typed at once.
                    Timer {
                        id: focusLater
                        interval: 0
                        onTriggered: password.forceActiveFocus()
                    }
                    onAskingChanged: if (networkEntry.asking) focusLater.restart()
                }
            }
        }
    }

    // Everything past joining (disconnect, forget, edit a saved network) lives in the system's network settings,
    // which Material's Details opens too.
    IrisButton {
        Layout.fillWidth: true
        Layout.topMargin: 2 * root.d
        quiet: true
        implicitHeight: Math.round(34 * root.d)
        buttonRadius: root.rowRadius
        text: Translation.tr("Details")
        onClicked: {
            AppLauncher.launchNetworkSettings(Network.ethernet)
            GlobalStates.controlPanelOpen = false
        }
    }
}
'''.encode()

def digest(data):
    return hashlib.sha256(data.rstrip()+b"\n").hexdigest()

def write(path,data,expected=None):
    if path.is_symlink():
        raise RuntimeError("Symlink: "+str(path))
    with tempfile.NamedTemporaryFile(dir=path.parent,delete=False) as f:
        tmp=Path(f.name)
        f.write(data)
        f.flush()
        os.fsync(f.fileno())
    try:
        tmp.chmod(0o644)
        if expected is not None and path.read_bytes()!=expected:
            raise RuntimeError("Changed during check; retry")
        os.replace(tmp,path)
    finally:
        tmp.unlink(missing_ok=True)

def run(mode):
    if not target.is_file() or target.resolve()!=target or target.stat().st_uid!=0:
        print("Missing or nonstandard Iris file. Skipped.")
        return
    data=target.read_bytes()
    last=state/"previous.qml"
    if mode=="restore":
        if data==qml and last.exists() and digest(last.read_bytes()) in known:
            write(target,last.read_bytes(),data)
            print("Restored pre-install list.")
        else:
            print("No matching managed list to restore.")
        return
    if digest(data)==digest(qml) or (digest(data) not in known and b"Flickable {" in data and b".slice(0, 8)" not in data):
        print("Scrolling already present. No write.")
        return
    if digest(data) not in known:
        print("Unrecognized Iris revision. Left intact; scrolling may need a new patch.")
        return
    if not all((target.parent/name).is_file() for name in ["IrisScrollBar.qml","IrisScrollFeel.qml"]):
        print("Iris scroll components unavailable. Skipped.")
        return
    if mode=="check":
        print("Compatible with the bundled scrolling fix.")
        return
    write(state/(digest(data)+".qml"),data)
    write(last,data)
    write(target,qml,data)
    print("Applied. Next shell load will use the new list.")

marker="# Managed by iris-persist.py\n"
files={unit+".service":f"""[Unit]
Description=Check Iris Wi-Fi scrolling
Before=display-manager.service
After=local-fs.target

[Service]
Type=oneshot
ExecStart=/usr/bin/python3 -I {helper} apply
NoNewPrivileges=yes
ProtectHome=yes
PrivateTmp=yes

[Install]
WantedBy=multi-user.target
""",unit+".path":f"""[Unit]
Description=Watch Iris Wi-Fi QML replacements

[Path]
PathChanged={target}
Unit={unit}.service

[Install]
WantedBy=multi-user.target
"""}
def ctl(*args):
    subprocess.run(["/usr/bin/systemctl",*args],check=True)

def main(mode):
    if mode=="check":
        return run(mode)
    if os.getuid()!=0:
        sys.exit("Run via sudo /usr/bin/python3 -I")
    if state.is_symlink():
        sys.exit("Unsafe state directory")
    state.mkdir(mode=0o700,exist_ok=True)
    if state.stat().st_uid or state.stat().st_mode & 0o022:
        sys.exit("Unsafe state permissions")
    if mode=="apply":
        with (state/"lock").open("a") as lock:
            fcntl.flock(lock,fcntl.LOCK_EX)
            if not (state/"disabled").exists():
                run(mode)
        return
    for name in files:
        p=units/name
        if p.is_symlink() or (p.exists() and not p.read_text().startswith(marker)):
            sys.exit("Unmanaged unit: "+name)
    if mode=="remove":
        (state/"disabled").touch()
        for ext in [".path",".service"]:
            if (units/(unit+ext)).exists():
                ctl("disable","--now",unit+ext)
        run("restore")
        for name in files:
            (units/name).unlink(missing_ok=True)
        helper.unlink(missing_ok=True)
        ctl("daemon-reload")
        return
    write(helper,Path(__file__).read_bytes())
    for name,body in files.items():
        write(units/name,(marker+body).encode())
    (state/"disabled").unlink(missing_ok=True)
    ctl("daemon-reload")
    ctl("enable","--now",unit+".path",unit+".service")
    run("check")

if __name__=="__main__":
    if len(sys.argv)!=2 or sys.argv[1] not in ("check","install","apply","remove"):
        sys.exit("Choose check, install, apply or remove")
    main(sys.argv[1])
