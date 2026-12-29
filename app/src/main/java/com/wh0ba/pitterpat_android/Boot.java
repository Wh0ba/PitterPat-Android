package com.wh0ba.pitterpat_android;

import android.content.*;
import android.provider.Settings;

public final class Boot extends BroadcastReceiver {
    @Override public void onReceive(Context context, Intent intent) {
        if (Intent.ACTION_BOOT_COMPLETED.equals(intent.getAction())
                && context.getSharedPreferences("pet",0).getBoolean("autostart",false)
                && Settings.canDrawOverlays(context)) {
            try {
                context.startForegroundService(new Intent(context,PetService.class).setAction(PetService.ACTION_START));
            } catch (IllegalStateException | SecurityException restricted) {
                // Some manufacturers restrict background starts until the next manual launch.
            }
        }
    }
}
