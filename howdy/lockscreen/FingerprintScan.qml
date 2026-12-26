import QtQuick
import QtQuick.Shapes

// MIRROR of the canonical ryoku/ui/FingerprintScan.qml (Ryoku.Ui). This bundle
// is standalone/offline and cannot import Ryoku.Ui, so it vendors its own copy
// (as it does for SddmComponents). Keep the body in sync with the canonical.
//
// Shared fingerprint scan / unlock visual. Self-contained (QtQuick +
// QtQuick.Shapes only, no palette singleton), state-driven, no auth logic: a
// parent binds `phase` (+ `progress` for enroll) and this only draws. That is
// what lets one component ride above every lock skin with zero per-theme code.
//
// phase:  off      hidden (no reader / no enrolled finger)
//         ready    armed and listening (a calm breath)
//         scanning a finger is being read (accent fills the ridges bottom-up)
//         success  matched (ridges full, ring completes, a small settle)
//         fail     no match (warm-red flush + shake, parent re-arms)
//         enroll   recording: ridges + ring fill to `progress` (0..1)
Item {
    id: root

    property string phase: "ready"
    property real progress: 0
    property color accent: "#ffb59b"
    property color ink: "#efe3dd"
    property int sizePx: 92
    property int ringW: Math.max(2, Math.round(sizePx * 0.03))

    implicitWidth: sizePx
    implicitHeight: sizePx
    visible: opacity > 0.01
    opacity: phase === "off" ? 0 : 1
    Behavior on opacity { NumberAnimation { duration: 200; easing.type: Easing.OutCubic } }

    readonly property color failCol: "#e0806f"
    readonly property color liveCol: phase === "fail" ? failCol : accent

    property real revealDur: phase === "scanning" ? 1350 : 300
    property real reveal: (phase === "scanning" || phase === "success" || phase === "fail")
        ? 1 : (phase === "enroll" ? Math.max(0, Math.min(1, progress)) : 0)
    property real ringSweep: Math.min(359.9, (phase === "success" || phase === "fail")
        ? 360 : (phase === "enroll" ? 360 * Math.max(0, Math.min(1, progress)) : 0))
    Behavior on reveal { NumberAnimation { duration: root.revealDur; easing.type: Easing.OutCubic } }
    Behavior on ringSweep { NumberAnimation { duration: 450; easing.type: Easing.OutCubic } }

    // iOS Face ID style smiley face glyph in a 24x24 box, scaled to fit and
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

    component Ridges: FaceGlyph {}

    Item {
        id: content
        anchors.fill: parent
        transform: Translate { id: shakeT; x: 0 }

        // sensor disc
        Rectangle {
            anchors.fill: parent
            radius: width / 2
            color: Qt.rgba(root.ink.r, root.ink.g, root.ink.b, 0.05)
            border.width: 1
            border.color: Qt.rgba(root.ink.r, root.ink.g, root.ink.b, 0.14)
        }

        // completion ring (draws on success / fills on enroll)
        Shape {
            anchors.fill: parent
            antialiasing: true
            ShapePath {
                strokeColor: root.liveCol
                strokeWidth: root.ringW
                fillColor: "transparent"
                capStyle: ShapePath.RoundCap
                PathAngleArc {
                    centerX: root.width / 2
                    centerY: root.height / 2
                    radiusX: root.width / 2 - root.ringW
                    radiusY: root.height / 2 - root.ringW
                    startAngle: -90
                    sweepAngle: root.ringSweep
                }
            }
        }

        // Face ID glyph: dim base + accent reveal from the bottom
        Item {
            id: fpBox
            width: root.sizePx * 0.58
            height: width
            anchors.centerIn: parent

            FaceGlyph {
                anchors.fill: parent
                col: Qt.rgba(root.ink.r, root.ink.g, root.ink.b, 0.5)
            }

            Item {
                width: parent.width
                height: parent.height * root.reveal
                anchors.bottom: parent.bottom
                clip: true
                FaceGlyph {
                    width: fpBox.width
                    height: fpBox.height
                    anchors.bottom: parent.bottom
                    col: root.liveCol
                }
            }

            // the read line, riding the reveal boundary while scanning
            Rectangle {
                width: parent.width * 1.16
                x: -parent.width * 0.08
                height: 1
                color: root.accent
                y: parent.height * (1 - root.reveal)
                opacity: root.phase === "scanning" ? 0.9 : 0
                Behavior on opacity { NumberAnimation { duration: 150 } }
            }
        }
    }

    // a calm breath while armed and waiting
    SequentialAnimation {
        running: root.phase === "ready"
        loops: Animation.Infinite
        alwaysRunToEnd: true
        NumberAnimation { target: content; property: "opacity"; from: 0.72; to: 1; duration: 1700; easing.type: Easing.InOutSine }
        NumberAnimation { target: content; property: "opacity"; to: 0.72; duration: 1700; easing.type: Easing.InOutSine }
    }
    Binding {
        target: content
        property: "opacity"
        value: 1
        when: root.phase !== "ready"
    }

    // a small settle on success, a short shake on fail
    SequentialAnimation {
        id: pop
        NumberAnimation { target: content; property: "scale"; from: 1; to: 1.045; duration: 160; easing.type: Easing.OutBack }
        NumberAnimation { target: content; property: "scale"; to: 1; duration: 220; easing.type: Easing.OutCubic }
    }
    SequentialAnimation {
        id: shake
        loops: 2
        NumberAnimation { target: shakeT; property: "x"; to: -3; duration: 55 }
        NumberAnimation { target: shakeT; property: "x"; to: 3; duration: 55 }
        NumberAnimation { target: shakeT; property: "x"; to: 0; duration: 55 }
    }
    onPhaseChanged: {
        if (phase === "success")
            pop.restart();
        else if (phase === "fail")
            shake.restart();
    }
}
