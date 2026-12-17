package org.tideisle.game;

import android.text.Editable;
import android.text.Selection;
import android.view.KeyEvent;
import android.view.inputmethod.BaseInputConnection;
import quad_native.QuadNative;

/** 仅把已确认文字交给游戏。拼音和候选词保存在本地 Editable，不把 n/ni/你 逐次写入。 */
final class GameInput extends BaseInputConnection {
    private final GameSurface view;
    private boolean closed;
    GameInput(GameSurface view) {
        super(view, true);
        this.view = view;
    }
    private boolean active() { return !closed && view.current(this); }
    private void clearComposition() {
        Editable text = getEditable();
        removeComposingSpans(text);
        text.clear();
        Selection.setSelection(text, 0);
    }
    @Override public boolean commitText(CharSequence value, int cursor) {
        if (!active()) return false;
        String text = value.toString();
        clearComposition();
        for (int i = 0; i < text.length();) {
            int cp = text.codePointAt(i);
            if (cp == '\n') view.tap(KeyEvent.KEYCODE_ENTER);
            else if (!Character.isISOControl(cp)) QuadNative.surfaceOnCharacter(cp);
            i += Character.charCount(cp);
        }
        return true;
    }
    @Override public boolean finishComposingText() {
        if (!active()) return false;
        return commitText(getEditable(), 1);
    }
    @Override public void closeConnection() {
        closed = true;
        clearComposition();
        super.closeConnection();
    }
    @Override public boolean deleteSurroundingText(int before, int after) {
        if (!active()) return false;
        if (getEditable().length() != 0) return super.deleteSurroundingText(before, after);
        if (before > 0) view.tap(KeyEvent.KEYCODE_DEL);
        if (after > 0) view.tap(KeyEvent.KEYCODE_FORWARD_DEL);
        return true;
    }
    @Override public boolean deleteSurroundingTextInCodePoints(int before, int after) {
        return deleteSurroundingText(before, after);
    }
    @Override public boolean performEditorAction(int action) {
        if (!active()) return false;
        finishComposingText();
        view.tap(KeyEvent.KEYCODE_ENTER);
        return true;
    }
}
