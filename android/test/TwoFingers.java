package org.tideisle.gesture;

import android.app.Activity;
import android.app.Instrumentation;
import android.app.UiAutomation;
import android.graphics.Rect;
import android.os.Bundle;
import android.os.SystemClock;
import android.view.InputDevice;
import android.view.MotionEvent;
import android.view.accessibility.AccessibilityNodeInfo;

/** 测试进程自带 Instrumentation，不重启游戏。只向前台的潮生岛发送触摸序列。 */
public final class TwoFingers extends Instrumentation {
    private static final String GAME = "org.tideisle.game";
    private final MotionEvent.PointerProperties[] props = new MotionEvent.PointerProperties[2];
    private final MotionEvent.PointerCoords[] coords = new MotionEvent.PointerCoords[2];
    private Bundle args;
    private UiAutomation ui;
    private long down;
    private int count, sent;

    @Override public void onCreate(Bundle arguments) {
        super.onCreate(arguments);
        args = arguments == null ? Bundle.EMPTY : arguments;
        start();
    }

    private int number(String name, int fallback) {
        String value = args.getString(name);
        if (value == null && fallback < 0) throw new IllegalArgumentException("Missing -e " + name);
        return value == null ? fallback : Integer.parseInt(value);
    }

    private final class Finger {
        final int id, x, y, endX, endY, ms;
        Finger(int index, Rect screen) {
            id = index;
            String key = index == 0 ? "a" : "b";
            x = number(key + "x", -1); y = number(key + "y", -1);
            endX = number(key + "x2", x); endY = number(key + "y2", y);
            ms = number(key + "ms", 1000);
            if (!screen.contains(x, y) || !screen.contains(endX, endY) || ms < 16 || ms > 60000)
                throw new IllegalArgumentException(key + ": expected coordinates inside " + screen + ", duration 16..60000 ms");
        }
        void fill(int slot, long elapsed) {
            props[slot].id = id;
            props[slot].toolType = MotionEvent.TOOL_TYPE_FINGER;
            float fraction = Math.min(1f, (float)elapsed / ms);
            coords[slot].x = x + (endX - x) * fraction;
            coords[slot].y = y + (endY - y) * fraction;
            coords[slot].pressure = 1;
            coords[slot].size = .05f;
        }
    }

    private Rect gameBounds() {
        AccessibilityNodeInfo root = ui.getRootInActiveWindow();
        if (root == null || !GAME.contentEquals(String.valueOf(root.getPackageName())))
            throw new IllegalStateException("Bring " + GAME + " to foreground and close other windows");
        Rect rect = new Rect();
        root.getBoundsInScreen(rect);
        return rect;
    }

    private void send(int action, int pointers) {
        MotionEvent event = MotionEvent.obtain(down, SystemClock.uptimeMillis(), action, pointers,
            props, coords, 0, 0, 1, 1, 0, 0, InputDevice.SOURCE_TOUCHSCREEN, 0);
        try {
            if (!ui.injectInputEvent(event, true)) throw new IllegalStateException("Rejected: " + event.getActionMasked());
            sent++;
        } finally { event.recycle(); }
    }

    private long gesture() {
        Rect screen = gameBounds();
        Finger first = new Finger(0, screen), second = new Finger(1, screen);
        for (int i = 0; i < 2; i++) {
            props[i] = new MotionEvent.PointerProperties();
            coords[i] = new MotionEvent.PointerCoords();
        }
        first.fill(0, 0); second.fill(1, 0);
        down = SystemClock.uptimeMillis();
        send(MotionEvent.ACTION_DOWN, 1);
        count = 1;
        if (!screen.equals(gameBounds())) throw new IllegalStateException("Window changed");
        send(MotionEvent.ACTION_POINTER_DOWN | (1 << MotionEvent.ACTION_POINTER_INDEX_SHIFT), 2);
        count = 2;
        long checkAt = down + 100;
        while (count > 0) {
            int deadline = count == 2 ? Math.min(first.ms, second.ms) : first.ms;
            long remaining = down + deadline - SystemClock.uptimeMillis();
            if (remaining > 0) SystemClock.sleep(Math.min(16, remaining));
            long now = SystemClock.uptimeMillis();
            if (now >= checkAt) {
                if (!screen.equals(gameBounds())) throw new IllegalStateException("Window changed");
                checkAt = now + 100;
            }
            long elapsed = now - down;
            first.fill(0, elapsed);
            if (count == 2) second.fill(1, elapsed);
            send(MotionEvent.ACTION_MOVE, count);
            if (elapsed < deadline) continue;
            if (count == 2) {
                // 允许 0 号指头先抬起；剩下的 1 号指头移至槽位 0，但 ID 不变。
                int lift = first.ms < second.ms ? 0 : 1;
                send(MotionEvent.ACTION_POINTER_UP | (lift << MotionEvent.ACTION_POINTER_INDEX_SHIFT), 2);
                count = 1;
                if (lift == 0) first = second;
                first.fill(0, elapsed);
            }
            if (elapsed >= first.ms) {
                send(MotionEvent.ACTION_UP, 1);
                count = 0;
            }
        }
        return SystemClock.uptimeMillis() - down;
    }

    @Override public void onStart() {
        Bundle result = new Bundle();
        int status = Activity.RESULT_CANCELED;
        try {
            ui = getUiAutomation();
            long duration = gesture();
            result.putString(REPORT_KEY_STREAMRESULT, "\nOK events=" + sent + " durationMs=" + duration + "\n");
            status = Activity.RESULT_OK;
        } catch (RuntimeException e) {
            if (count > 0) {
                try { send(MotionEvent.ACTION_CANCEL, count); } catch (RuntimeException ignored) {}
            }
            result.putString(REPORT_KEY_STREAMRESULT, "\nERROR: " + e + "\n");
        }
        finish(status, result);
    }
}
