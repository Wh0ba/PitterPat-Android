package com.wh0ba.pitterpat_android;

import android.content.SharedPreferences;

/** Native IDs are stable across upgrades. ID 22 was removed in 0.4.0. */
final class SpeciesChoice {
    static final int REMOVED = 22;
    static final int NATIVE_ID_COUNT = 50;

    static boolean valid(int species) {
        return species >= 0 && species < NATIVE_ID_COUNT && species != REMOVED;
    }

    static int selected(SharedPreferences prefs) {
        int species = prefs.getInt("species", 0);
        return valid(species) ? species : 0;
    }

    static int coat(SharedPreferences prefs) {
        return valid(prefs.getInt("species", 0)) ? prefs.getInt("coat", 0) : 0;
    }

    static void migrate(SharedPreferences prefs) {
        if (!valid(prefs.getInt("species", 0))) {
            prefs.edit().putInt("species", 0).putInt("coat", 0).apply();
        }
    }
}
