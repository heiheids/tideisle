package org.tideisle.game;

import android.content.Context;
import android.hardware.input.InputManager;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import quad_native.QuadNative;

/** 标准 Android 手柄。只在 UI 线程更新；轴和按键分开保留，避免扳机和方向键互相覆盖。 */
final class GameController implements InputManager.InputDeviceListener {
    private final InputManager manager;
    private int device = -1, keys, axes;
    private float lx, ly, rx, ry;

    GameController(Context context) {
        manager = context.getSystemService(InputManager.class);
        manager.registerInputDeviceListener(this, null);
    }
    void detach() {
        manager.unregisterInputDeviceListener(this);
        clear();
    }
    void clear() {
        if (device == -1) return;
        device = -1;
        keys = axes = 0;
        lx = ly = rx = ry = 0;
        QuadNative.padState(-1, 0, 0, 0, 0);
    }
    @Override public void onInputDeviceAdded(int id) {}
    @Override public void onInputDeviceRemoved(int id) { if (device == id) clear(); }
    @Override public void onInputDeviceChanged(int id) { if (device == id) clear(); }

    // 与 gamepad.rs 的 XInput 位定义一致。
    private static int bit(int code) {
        switch (code) {
            case KeyEvent.KEYCODE_DPAD_UP: return 1;
            case KeyEvent.KEYCODE_DPAD_DOWN: return 2;
            case KeyEvent.KEYCODE_DPAD_LEFT: return 4;
            case KeyEvent.KEYCODE_DPAD_RIGHT: return 8;
            case KeyEvent.KEYCODE_BUTTON_START: return 16;
            case KeyEvent.KEYCODE_BUTTON_SELECT: return 32;
            case KeyEvent.KEYCODE_BUTTON_THUMBL: return 64;
            case KeyEvent.KEYCODE_BUTTON_THUMBR: return 128;
            case KeyEvent.KEYCODE_BUTTON_L1: return 256;
            case KeyEvent.KEYCODE_BUTTON_R1: return 512;
            case KeyEvent.KEYCODE_BUTTON_A: return 4096;
            case KeyEvent.KEYCODE_BUTTON_B: return 8192;
            case KeyEvent.KEYCODE_BUTTON_X: return 16384;
            case KeyEvent.KEYCODE_BUTTON_Y: return 32768;
            case KeyEvent.KEYCODE_BUTTON_L2: return 65536;
            case KeyEvent.KEYCODE_BUTTON_R2: return 131072;
            default: return 0;
        }
    }
    boolean key(int code, KeyEvent e, boolean down) {
        int mask = bit(code);
        InputDevice source = e.getDevice();
        if (mask == 0 || !(e.isFromSource(InputDevice.SOURCE_GAMEPAD) ||
                e.isFromSource(InputDevice.SOURCE_JOYSTICK) ||
                (e.isFromSource(InputDevice.SOURCE_DPAD) && source != null &&
                source.supportsSource(InputDevice.SOURCE_GAMEPAD)))) return false;
        if (device != -1 && device != e.getDeviceId()) return true;
        if (down && e.getRepeatCount() == 0) device = e.getDeviceId();
        if (device == -1) return true;
        keys = down ? keys | mask : keys & ~mask;
        QuadNative.padState(keys | axes, lx, ly, rx, ry);
        return true;
    }
    boolean motion(MotionEvent e) {
        if (!e.isFromSource(InputDevice.SOURCE_JOYSTICK) || e.getActionMasked() != MotionEvent.ACTION_MOVE) return false;
        if (device != -1 && device != e.getDeviceId()) return true;
        device = e.getDeviceId();
        lx = e.getAxisValue(MotionEvent.AXIS_X);
        ly = e.getAxisValue(MotionEvent.AXIS_Y);
        InputDevice pad = e.getDevice();
        boolean standard = pad != null && pad.getMotionRange(MotionEvent.AXIS_Z, e.getSource()) != null;
        rx = e.getAxisValue(standard ? MotionEvent.AXIS_Z : MotionEvent.AXIS_RX);
        ry = e.getAxisValue(standard ? MotionEvent.AXIS_RZ : MotionEvent.AXIS_RY);
        float x = e.getAxisValue(MotionEvent.AXIS_HAT_X), y = e.getAxisValue(MotionEvent.AXIS_HAT_Y);
        axes = (x < -0.5f ? 4 : x > 0.5f ? 8 : 0) | (y < -0.5f ? 1 : y > 0.5f ? 2 : 0);
        if (Math.max(e.getAxisValue(MotionEvent.AXIS_LTRIGGER), e.getAxisValue(MotionEvent.AXIS_BRAKE)) > 0.16f) axes |= 65536;
        if (Math.max(e.getAxisValue(MotionEvent.AXIS_RTRIGGER), e.getAxisValue(MotionEvent.AXIS_GAS)) > 0.16f) axes |= 131072;
        QuadNative.padState(keys | axes, lx, ly, rx, ry);
        return true;
    }
}
