package com.wh0ba.pitterpat_android;

import android.accessibilityservice.AccessibilityService;
import android.graphics.Rect;
import android.view.accessibility.AccessibilityEvent;
import android.view.accessibility.AccessibilityNodeInfo;

public final class FollowService extends AccessibilityService {
    @Override public void onInterrupt() {}
    @Override public void onAccessibilityEvent(AccessibilityEvent event) {
        if (!PetService.listening() || event.isPassword() ||
            getPackageName().contentEquals(String.valueOf(event.getPackageName()))) return;
        AccessibilityNodeInfo node = event.getSource();
        if (node == null) return;
        try {
            if (!node.isVisibleToUser() || node.isPassword() || node.isEditable()) return;
            Rect r = new Rect();
            node.getBoundsInScreen(r);
            if (!r.isEmpty()) PetService.point(r.exactCenterX(), r.exactCenterY());
        } finally {
            node.recycle();
        }
    }
}
