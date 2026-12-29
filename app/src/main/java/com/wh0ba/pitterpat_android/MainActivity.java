package com.wh0ba.pitterpat_android;

import android.Manifest;
import android.accessibilityservice.AccessibilityServiceInfo;
import android.app.Activity;
import android.app.AlertDialog;
import android.app.NotificationManager;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.content.res.ColorStateList;
import android.graphics.*;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.provider.Settings;
import android.view.*;
import android.view.accessibility.AccessibilityManager;
import android.widget.*;

public final class MainActivity extends Activity implements SharedPreferences.OnSharedPreferenceChangeListener {
    private static final int PAPER = 0xfffffaf1, INK = 0xff382d28, MUTED = 0xff6c5f54;
    private static final int PINE = 0xff215948, MINT = 0xffe2f1e7, SAND = 0xfff4ead9;
    private static final int FILL = -1, WRAP = -2;
    private static final int OVERLAY = 4, ALERTS = 5;
    private SharedPreferences prefs;
    private TextView state, measure, hint, caption;
    private Button primary, stop, follow, notifications;
    private CatView cat;
    private LinearLayout panel;
    private ScrollView scroll;
    private final Button[] tabs = new Button[4];
    private final Bitmap[] portraits = new Bitmap[SpeciesChoice.NATIVE_ID_COUNT];
    private int tab;
    private boolean awaitingStart;
    private org.json.JSONObject catalog;
    private org.json.JSONArray animals;
    private static final int[] COLORS = {0xffff6f61, 0xffffc94d, 0xff7cc66a, 0xff56b4f0, 0xffa78bfa, 0xffff8fb8};
    private static final String[] PACES = {"Dawdle", "Relaxed", "Normal", "Quick", "Instant"};
    private static final float[] SPEEDS = {.5f, .75f, 1, 1.5f, 2};

    private void loadCatalog() {
        try (java.io.InputStream stream = getAssets().open("catalog.json");
             java.io.ByteArrayOutputStream out = new java.io.ByteArrayOutputStream()) {
            byte[] buffer = new byte[4096];
            for (int n; (n = stream.read(buffer)) != -1;) out.write(buffer, 0, n);
            catalog = new org.json.JSONObject(out.toString("UTF-8"));
            animals = catalog.getJSONArray("species");
        } catch (Exception e) {
            throw new IllegalStateException("Cannot read packaged pet catalog", e);
        }
    }

    private int species() { return SpeciesChoice.selected(prefs); }
    private org.json.JSONObject animal(int stableId) {
        for (int i = 0; i < animals.length(); i++) {
            org.json.JSONObject a = animals.optJSONObject(i);
            if (a.optInt("index", -1) == stableId) return a;
        }
        return animals.optJSONObject(0);
    }
    private org.json.JSONObject animal() { return animal(species()); }
    private String[] values(org.json.JSONArray array) {
        String[] options = new String[array.length()];
        for (int i = 0; i < options.length; i++) {
            String title = array.optString(i).replace('-', ' ');
            options[i] = Character.toUpperCase(title.charAt(0)) + title.substring(1);
        }
        return options;
    }
    private Bitmap portrait(int index) {
        if (portraits[index] == null) {
            try (java.io.InputStream s = getAssets().open("portraits/" + index + ".png")) {
                portraits[index] = BitmapFactory.decodeStream(s);
            } catch (java.io.IOException ignored) {}
        }
        return portraits[index];
    }
    @Override public void onCreate(Bundle saved) {
        super.onCreate(saved);
        prefs = getSharedPreferences("pet", MODE_PRIVATE);
        SpeciesChoice.migrate(prefs);
        loadCatalog();
        awaitingStart = saved != null && saved.getBoolean("pending");
        getWindow().setStatusBarColor(PAPER);
        getWindow().setNavigationBarColor(PAPER);
        getWindow().getDecorView().setSystemUiVisibility(
            View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR | View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR);
        if (Build.VERSION.SDK_INT >= 30) getWindow().setDecorFitsSystemWindows(false);
        scroll = new ScrollView(this);
        scroll.setBackgroundColor(PAPER);
        if (Build.VERSION.SDK_INT >= 30) scroll.setOnApplyWindowInsetsListener((v, insets) -> {
            Insets pad = insets.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
            v.setPadding(pad.left, pad.top, pad.right, pad.bottom);
            return insets;
        });
        LinearLayout page = column();
        int gap = Math.max(dp(20), (getResources().getDisplayMetrics().widthPixels - dp(520)) / 2);
        page.setPadding(gap, dp(20), gap, dp(24));
        scroll.addView(page, FILL, WRAP);
        LinearLayout top = row(page, 0);
        top.addView(label("PitterPat", 30, INK, true), new LinearLayout.LayoutParams(0, WRAP, 1));
        state = label("", 13, PINE, true);
        state.setPadding(dp(12), dp(6), dp(12), dp(6));
        state.setAccessibilityLiveRegion(View.ACCESSIBILITY_LIVE_REGION_POLITE);
        top.addView(state);

        FrameLayout scene = new FrameLayout(this);
        scene.setBackground(round(0xfffce6c6, 24));
        scene.setClipToOutline(true);
        scene.addView(new Meadow(), FILL, FILL);
        cat = new CatView(this);
        cat.setAlpha(previewOpacity(prefs.getInt(OverlayOpacity.KEY,OverlayOpacity.DEFAULT)));
        cat.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        scene.addView(cat, new FrameLayout.LayoutParams(dp(156), dp(156), Gravity.CENTER));
        add(page, scene, 12, dp(164));
        LinearLayout identity = row(page, 8);
        caption = label("", 18, INK, true);
        identity.addView(caption, new LinearLayout.LayoutParams(0, WRAP, 1));
        identity.addView(button("Choose pet  ▾", SAND, INK, v -> choosePet()));
        LinearLayout actions = row(page, 8);
        primary = button("", PINE, Color.WHITE, v -> {
            if (isActive() && !isHidden()) prefs.edit().putBoolean("paused", true).apply();
            else {
                if (prefs.getBoolean("paused", false)) prefs.edit().putBoolean("paused", false).apply();
                startOrShow();
            }
        });
        actions.addView(primary, new LinearLayout.LayoutParams(0, WRAP, 1));
        stop = button("Stop", SAND, INK, v -> {
            awaitingStart = false;
            stopService(new Intent(this, PetService.class));
        });
        LinearLayout.LayoutParams secondary = new LinearLayout.LayoutParams(WRAP, WRAP);
        secondary.setMarginStart(dp(10));
        actions.addView(stop, secondary);
        hint = label("", 14, MUTED, false);
        add(page, hint, 8, WRAP);
        LinearLayout navigation = row(page, 14);
        navigation.setBackground(round(SAND, 18));
        navigation.setPadding(dp(3), dp(3), dp(3), dp(3));
        String[] labels = {"Look", "Tricks", "Motion", "Setup"};
        for (int i = 0; i < tabs.length; i++) {
            final int selected = i;
            Button b = button(labels[i], SAND, PINE, v -> {
                tab = selected;
                showTab();
            });
            b.setMinHeight(dp(44));
            b.setMinimumWidth(0);
            b.setMinWidth(0);
            b.setPadding(dp(1), dp(8), dp(1), dp(8));
            b.setTextSize(14);
            navigation.addView(b, new LinearLayout.LayoutParams(0, WRAP, 1));
            tabs[i] = b;
        }
        panel = column();
        add(page, panel, 0, WRAP);
        tab = saved == null ? 0 : saved.getInt("tab");
        showTab();
        setContentView(scroll);
    }

    private void choosePet() {
        LinearLayout area = column();
        area.setPadding(dp(12), dp(12), dp(12), dp(4));
        EditText search = new EditText(this);
        search.setHint("Search " + animals.length() + " pets");
        search.setSingleLine(true);
        search.setTextSize(16);
        search.setTextColor(INK);
        search.setBackground(round(SAND, 14));
        search.setPadding(dp(16), dp(10), dp(16), dp(10));
        add(area, search, 0, dp(48));
        GridView grid = new GridView(this);
        grid.setNumColumns(3);
        grid.setHorizontalSpacing(dp(6));
        grid.setVerticalSpacing(dp(6));
        grid.setStretchMode(GridView.STRETCH_COLUMN_WIDTH);
        int available = getResources().getDisplayMetrics().heightPixels;
        add(area, grid, 12, Math.max(dp(108), Math.min(dp(480), (int) (available * .55))));
        AlertDialog dialog = new AlertDialog.Builder(this).setView(area).setNegativeButton("Cancel", null).create();
        java.util.ArrayList<Integer> matches = new java.util.ArrayList<>();
        BaseAdapter adapter = new BaseAdapter() {
            public int getCount() { return matches.size(); }
            public Object getItem(int position) { return matches.get(position); }
            public long getItemId(int position) { return matches.get(position); }
            public View getView(int position, View old, ViewGroup parent) {
                int index = matches.get(position);
                LinearLayout cell;
                if (old == null) {
                    cell = column();
                    cell.setGravity(Gravity.CENTER);
                    cell.setPadding(dp(2), dp(6), dp(2), dp(6));
                    ImageView image = new ImageView(MainActivity.this);
                    cell.addView(image, dp(61), dp(61));
                    TextView name = label("", 13, INK, true);
                    name.setGravity(Gravity.CENTER);
                    name.setMinLines(2);
                    cell.addView(name, FILL, WRAP);
                } else cell = (LinearLayout) old;
                ((ImageView)cell.getChildAt(0)).setImageBitmap(portrait(index));
                TextView name = (TextView)cell.getChildAt(1);
                name.setText(animal(index).optString("name"));
                name.setTextColor(index == species() ? Color.WHITE : INK);
                cell.setBackground(round(index == species() ? PINE : PAPER, 15));
                return cell;
            }
        };
        for (int i = 0; i < animals.length(); i++) matches.add(animals.optJSONObject(i).optInt("index", 0));
        grid.setAdapter(adapter);
        grid.setSelection(Math.max(0, matches.indexOf(species())));
        grid.setOnItemClickListener((parent, item, position, id) -> {
            int next = matches.get(position);
            if (next != species()) {
                prefs.edit().putInt("species", next).putInt("coat", 0).apply();
                showTab();
            }
            dialog.dismiss();
        });
        search.addTextChangedListener(new android.text.TextWatcher() {
            public void beforeTextChanged(CharSequence s, int a, int b, int c) {}
            public void onTextChanged(CharSequence s, int a, int b, int c) {}
            public void afterTextChanged(android.text.Editable s) {
                matches.clear();
                String term = s.toString().trim().toLowerCase(java.util.Locale.ROOT);
                for (int i = 0; i < animals.length(); i++) {
                    org.json.JSONObject pet = animals.optJSONObject(i);
                    if ((pet.optString("name") + " " + pet.optString("id")).toLowerCase(java.util.Locale.ROOT).contains(term))
                        matches.add(pet.optInt("index", 0));
                }
                adapter.notifyDataSetChanged();
                grid.setSelection(0);
            }
        });
        dialog.getWindow().setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_HIDDEN
                | WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE);
        dialog.show();
    }

    private void showTab() {
        for (int i = 0; i < tabs.length; i++) {
            tabs[i].setSelected(i == tab);
            tabs[i].setTextColor(i == tab ? Color.WHITE : INK);
            tabs[i].setBackground(round(i == tab ? PINE : SAND, 15));
        }
        panel.removeAllViews();
        follow = notifications = null;
        String coat = values(animal().optJSONArray("coats"))[prefs.getInt("coat", 0)];
        caption.setText(animal().optString("name") + " · " + coat);
        if (tab == 0) showLook();
        if (tab == 1) showTricks();
        if (tab == 2) showMotion();
        if (tab == 3) showSetup();
        refresh();
    }

    private interface Select { void pick(int index); }

    private void option(LinearLayout box, String title, String[] items, int selected, Select change) {
        LinearLayout line = row(box, 0);
        line.setMinimumHeight(dp(52));
        line.setPadding(dp(2), dp(5), dp(2), dp(5));
        line.setBackground(new RippleDrawable(ColorStateList.valueOf(0x22000000), round(Color.WHITE,12), null));
        line.addView(label(title, 16, INK, false), new LinearLayout.LayoutParams(0, WRAP, 1));
        TextView value = label(items[selected] + "   ▾", 15, PINE, true);
        value.setMaxWidth(dp(152));
        value.setGravity(Gravity.END);
        line.addView(value);
        line.setOnClickListener(v -> new AlertDialog.Builder(this).setTitle(title)
            .setSingleChoiceItems(items, selected, (d, i) -> {
                d.dismiss();
                change.pick(i);
                showTab();
            }).setNegativeButton("Cancel", null).show());
    }

    private void select(LinearLayout box, String title, String key, String[] items) {
        option(box, title, items, prefs.getInt(key,0), i -> prefs.edit().putInt(key,i).apply());
    }

    private void toggle(LinearLayout box, String title, String key, boolean fallback) {
        Switch toggle = new Switch(this);
        toggle.setText(title);
        toggle.setTextColor(INK);
        toggle.setSwitchPadding(dp(8));
        toggle.setTextSize(16);
        toggle.setMinHeight(dp(52));
        toggle.setChecked(prefs.getBoolean(key, fallback));
        int[][] states = {{android.R.attr.state_checked}, {}};
        toggle.setThumbTintList(new ColorStateList(states, new int[]{PINE, 0xff897c73}));
        toggle.setTrackTintList(new ColorStateList(states, new int[]{0xffa1d4bb, SAND}));
        toggle.setOnCheckedChangeListener((v, value) -> prefs.edit().putBoolean(key, value).apply());
        add(box, toggle, 0, WRAP);
    }

    private void sizeSlider(LinearLayout box,String title,String key,int fallback,int min,int max,
                            String units,java.util.function.IntConsumer previewSize) {
        LinearLayout header=row(box,10);
        header.addView(label(title,16,INK,false),new LinearLayout.LayoutParams(0,WRAP,1));
        TextView value=label("",15,PINE,true);
        header.addView(value);
        SeekBar bar=new SeekBar(this);
        bar.setContentDescription(title+" in "+units);
        bar.setMin(min); bar.setMax(max);
        bar.setProgress(Math.max(min,Math.min(max,prefs.getInt(key,fallback))));
        bar.setProgressTintList(ColorStateList.valueOf(PINE));
        bar.setThumbTintList(ColorStateList.valueOf(PINE));
        value.setText(bar.getProgress()+" "+units);
        previewSize.accept(bar.getProgress());
        bar.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            private boolean dragging;
            public void onProgressChanged(SeekBar seek,int size,boolean fromUser) {
                value.setText(size+" "+units);
                previewSize.accept(size);
                if(fromUser && !dragging) prefs.edit().putInt(key,size).apply();
            }
            public void onStartTrackingTouch(SeekBar seek) { dragging=true; }
            public void onStopTrackingTouch(SeekBar seek) {
                dragging=false;
                prefs.edit().putInt(key,seek.getProgress()).apply();
            }
        });
        add(box,bar,4,dp(48));
    }

    private void furnitureSize(LinearLayout box,boolean home) {
        FrameLayout scene=new FrameLayout(this);
        scene.setBackground(round(SAND,14));
        PicnicView art=new PicnicView(this,home);
        art.setImportantForAccessibility(View.IMPORTANT_FOR_ACCESSIBILITY_NO);
        scene.addView(art,new FrameLayout.LayoutParams(1,1,Gravity.CENTER));
        add(box,scene,8,dp(122));
        sizeSlider(box,home?"House size":"Picnic table size",
            home?PicnicView.HOUSE_SIZE:PicnicView.TABLE_SIZE,
            home?PicnicView.HOUSE_DEFAULT:PicnicView.TABLE_DEFAULT,
            home?PicnicView.HOUSE_MIN:PicnicView.TABLE_MIN,
            home?PicnicView.HOUSE_MAX:PicnicView.TABLE_MAX,"dp",size->{
                int width=dp(size);
                art.setLayoutParams(new FrameLayout.LayoutParams(width,
                    PicnicView.heightForWidth(home,width),Gravity.CENTER));
            });
    }

    private void showLook() {
        LinearLayout sizing = card(panel);
        select(sizing, "Coat", "coat", values(animal().optJSONArray("coats")));
        select(sizing, "Accessory", "accessory", values(catalog.optJSONArray("accessories")));
        select(sizing, "Outline", "outline", values(catalog.optJSONArray("outlines")));
        LinearLayout header = row(sizing, 10);
        header.addView(label("Pet size", 16, INK, false), new LinearLayout.LayoutParams(0, WRAP, 1));
        measure = label("", 15, PINE, true);
        header.addView(measure);
        SeekBar size = new SeekBar(this);
        size.setContentDescription("Pet size in dp");
        size.setMin(48);
        size.setMax(240);
        size.setProgress(prefs.getInt("size", 96));
        size.setProgressTintList(ColorStateList.valueOf(PINE));
        size.setThumbTintList(ColorStateList.valueOf(PINE));
        preview(size.getProgress());
        size.setOnSeekBarChangeListener(new SeekBar.OnSeekBarChangeListener() {
            private boolean dragging;
            public void onProgressChanged(SeekBar bar, int value, boolean fromUser) {
                preview(value);
                if (fromUser && !dragging) prefs.edit().putInt("size", value).apply();
            }
            public void onStartTrackingTouch(SeekBar bar) { dragging = true; }
            public void onStopTrackingTouch(SeekBar bar) {
                dragging = false;
                prefs.edit().putInt("size", bar.getProgress()).apply();
            }
        });
        add(sizing, size, 4, dp(48));

        add(sizing, label("Size applies to the floating pet. The preview stays framed here.", 14, MUTED, false), 2, WRAP);
        TextView opacityNote=label("",14,MUTED,false);
        sizeSlider(sizing,"Pet opacity",OverlayOpacity.KEY,OverlayOpacity.DEFAULT,
            OverlayOpacity.MIN,OverlayOpacity.MAX,"%",value->{
                float effective=previewOpacity(value);
                cat.setAlpha(effective);
                int actual=Math.round(effective*100);
                opacityNote.setText(actual<value
                    ?"Actual overlay: "+actual+"%. Android limits the opacity of tap-through windows."
                    :"Actual overlay: "+actual+"%. Applies to the floating pet.");
            });
        add(sizing,opacityNote,4,WRAP);
        LinearLayout furniture=card(panel);
        add(furniture,label("Picnic and house sizes",18,INK,true),0,WRAP);
        furnitureSize(furniture,false);
        furnitureSize(furniture,true);
        add(furniture,label("The illustrations preview the selected width. Sizes are fitted to the available screen space.",14,MUTED,false),4,WRAP);
        add(panel, button("Surprise me", MINT, PINE, v -> {
            java.util.Random r = new java.util.Random();
            org.json.JSONObject next = animals.optJSONObject(r.nextInt(animals.length()));
            prefs.edit().putInt("species", next.optInt("index", 0))
                .putInt("coat", r.nextInt(next.optJSONArray("coats").length()))
                .putInt("accessory", r.nextInt(catalog.optJSONArray("accessories").length())).apply();
            showTab();
        }), 12, WRAP);
    }

    private void showTricks() {
        LinearLayout box = card(panel);
        String[] tricks = values(animal().optJSONArray("moves"));
        add(box, label("Ask your " + animal().optString("name").toLowerCase(java.util.Locale.ROOT) + " to…", 18, INK, true), 0, WRAP);
        for (int i = 0; i < tricks.length; i++) {
            int move = i;
            add(box, button(tricks[i], MINT, PINE, v -> {
                scroll.smoothScrollTo(0, 0);
                cat.trick(move);
                PetService.trick(move);
            }), 8, WRAP);
        }
        add(box, button("Hide and come back", SAND, INK, v -> {
            scroll.smoothScrollTo(0, 0);
            cat.demoHide();
            PetService.demoHide();
        }), 8, WRAP);
    }

    private void number(LinearLayout panel, String title, String key, int fallback, String[] labels, int[] values) {
        int current = prefs.getInt(key,fallback);
        int selected = 0;
        for (int i=0; i<values.length; i++) if (values[i] == current) selected=i;
        option(panel,title,labels,selected,i -> prefs.edit().putInt(key,values[i]).apply());
    }

    private void showMotion() {
        LinearLayout box = card(panel);
        float speed = prefs.getFloat("speed",1f);
        int pace = 2;
        for (int i=0;i<SPEEDS.length;i++) if (speed == SPEEDS[i]) pace = i;
        option(box, "Follow speed", PACES, pace, i -> prefs.edit().putFloat("speed", SPEEDS[i]).apply());
        number(box,"Nap after","nap_after",25,new String[]{"10 sec","25 sec","1 min","5 min","1 hour"},new int[]{10,25,60,300,3600});
        number(box,"Frame limit","max_fps",60,new String[]{"30 fps","60 fps","120 fps","240 fps"},new int[]{30,60,120,240});
        toggle(box,"Sounds","sound",false);
        add(box,label("Higher frame limits use more battery. Your display and processor determine the actual frame rate.",14,MUTED,false),4,WRAP);

        LinearLayout roaming=card(panel);
        add(roaming,label("Random roaming",18,INK,true),0,WRAP);
        toggle(roaming,"Double-tap to roam",Roam.ENABLED,true);
        sizeSlider(roaming,"Roaming duration",Roam.SECONDS,Roam.DEFAULT_SECONDS,
            Roam.MIN_SECONDS,Roam.MAX_SECONDS,"sec",v -> {});
        add(roaming,label("Double-tap your pet to wander to random places on the screen. Tap or hold it to stop; it also stops when hidden, locked or the timer runs out. Uses your follow speed.",14,MUTED,false),4,WRAP);

        LinearLayout physics = card(panel);
        add(physics,label("Shake & gravity",18,INK,true),0,WRAP);
        toggle(physics,"Shake reactions",MotionSensors.SHAKE,true);
        float[] sensitivity={.7f,1f,1.4f};
        int level=1;
        for(int i=0;i<sensitivity.length;i++)
            if(prefs.getFloat(MotionSensors.SENSITIVITY,1f)==sensitivity[i]) level=i;
        option(physics,"Shake sensitivity",new String[]{"Low","Normal","High"},level,
            i -> prefs.edit().putFloat(MotionSensors.SENSITIVITY,sensitivity[i]).apply());
        number(physics,"Reaction cooldown",MotionSensors.COOLDOWN,2,
            new String[]{"1 sec","2 sec","4 sec","6 sec"},new int[]{1,2,4,6});
        toggle(physics,"Gravity and tilting",MotionSensors.GRAVITY,false);
        toggle(physics,"Vibration feedback",MotionSensors.VIBRATION,false);
        toggle(physics,"Disable motion while locked",MotionSensors.LOCKED_OFF,true);
        add(physics,label("Gently shake to wake your pet, double shake for a jump, or shake harder for dizziness. Repeated shaking causes a tumble and recovery. Tilt the phone to guide your pet when gravity is on. A shake spills the picnic food!",14,MUTED,false),4,WRAP);
        add(physics,label(MotionSensors.available(this)?
            "Motion stays on your device. The accelerometer rests when your pet is hidden or the screen is off.":
            "This device has no available accelerometer. Touch controls still work.",14,MUTED,false),5,WRAP);

        LinearLayout marker = card(panel);
        add(marker,label("Touch marker",18,INK,true),0,WRAP);
        String[] shapes = values(catalog.optJSONArray("shapes"));
        select(marker,"Shape","cursor",new String[]{"Off",shapes[0],shapes[1]});
        if (prefs.getInt("cursor",0) != 0) {
            String[] names = values(catalog.optJSONArray("colours"));
            int current = prefs.getInt("color",0);
            add(marker,label("Color · " + names[current],15,INK,false),2,WRAP);
            LinearLayout dots = row(marker,4);
            for (int i=0;i<COLORS.length;i++) {
                int choice = i;
                ImageButton dot = new ImageButton(this);
                dot.setContentDescription(names[i]);
                dot.setSelected(current == i);
                dot.setBackground(round(Color.WHITE, 20));
                GradientDrawable shape = round(COLORS[i],24);
                shape.setShape(GradientDrawable.OVAL);
                shape.setSize(dp(30),dp(30));
                shape.setStroke(dp(i == current ? 3 : 1),i == current ? INK : 0x33000000);
                dot.setImageDrawable(shape);
                dot.setOnClickListener(v -> {
                    prefs.edit().putInt("color",choice).apply();
                    showTab();
                });
                dots.addView(dot,new LinearLayout.LayoutParams(0,dp(48),1));
            }
        }
    }

    private void showSetup() {
        LinearLayout overlay = card(panel);
        add(overlay,label("Touch interaction",18,INK,true),0,WRAP);
        toggle(overlay,"Head-only touch (body tap-through)",PetService.HEAD_ONLY,true);
        add(overlay,label("Tap, double-tap or hold the small area on the pet’s head. Touches through its body reach the app below. A single tap on its head is still consumed. Disable this option for full-body interaction. Android may restrict overlays on protected screens.",14,MUTED,false),4,WRAP);
        toggle(overlay, "Start after reboot", "autostart", false);
        if (Build.VERSION.SDK_INT >= 30) toggle(overlay, "Hide in full screen", "fullscreen", false);
        toggle(overlay, "Show on lock screen", "lockscreen", false);
        add(overlay,label("While locked, your pet stays silent and ignores touches. Motion reactions are off by default while locked; change this in Motion. If Android hides the overlay, look for its portrait in the notification. Allow lock screen notifications to see it.",14,MUTED,false),4,WRAP);
        add(overlay,label("Android may limit automatic startup or hide overlays on sensitive screens.",14,MUTED,false),4,WRAP);
        LinearLayout movement = card(panel);
        boolean crossApp;
        try {
            getPackageManager().getServiceInfo(new android.content.ComponentName(this,getPackageName()+".FollowService"),0);
            crossApp=true;
        } catch (PackageManager.NameNotFoundException missing) { crossApp=false; }
        if(crossApp) {
            add(movement, label("Follow taps in other apps", 18, INK, true), 0, WRAP);
            add(movement, label("Try moving your finger here. In other apps, optional Accessibility access lets your pet follow the center of buttons and other controls you tap. Blank areas and swipes may be missed.", 15, MUTED, false), 7, WRAP);
            follow = button("", MINT, PINE, v -> accessibility());
            add(movement, follow, 12, WRAP);
        } else {
            add(movement,label("Standard edition",18,INK,true),0,WRAP);
            add(movement,label("Your pet follows taps here. In other apps, drag the pet to move it. The optional Follow edition adds cross-app following through Accessibility.",15,MUTED,false),7,WRAP);
        }
        LinearLayout adhkar = card(panel);
        add(adhkar,label("Islamic Adhkar · الأذكار",18,INK,true),0,WRAP);
        toggle(adhkar,"Show random Adhkar",AdhkarView.ENABLED,false);
        FrameLayout adhkarPreview=new FrameLayout(this);
        adhkarPreview.setBackground(round(SAND,14));
        add(adhkar,adhkarPreview,8,WRAP);
        sizeSlider(adhkar,"Adhkar text size",AdhkarView.SIZE,AdhkarView.SIZE_DEFAULT,
            AdhkarView.SIZE_MIN,AdhkarView.SIZE_MAX,"sp",size->{
                adhkarPreview.removeAllViews();
                int available=Math.max(dp(88),Math.min(dp(420),getResources().getDisplayMetrics().widthPixels-dp(95)));
                AdhkarView example=new AdhkarView(this,AdhkarView.PHRASES[0],size,available);
                adhkarPreview.setMinimumHeight(Math.max(dp(64),example.captionHeight+dp(8)));
                adhkarPreview.addView(example,new FrameLayout.LayoutParams(example.captionWidth,example.captionHeight,Gravity.CENTER));
            });
        number(adhkar,"Frequency",AdhkarView.INTERVAL,60,new String[]{"Often (15–45s)","Normal (30–90s)","Occasionally (1–3 min)"},
            new int[]{30,60,120});
        add(adhkar,label("سبحان الله  •  الحمدلله  •  استغفر الله",16,PINE,true),4,WRAP);
        add(adhkar,label("Your pet displays a random remembrance as outlined text for a few seconds. It stays quiet, never shows while locked, and uses no network or audio.",14,MUTED,false),4,WRAP);

        LinearLayout gestures = card(panel);
        add(gestures, label("Picnic and home", 18, INK, true), 0, WRAP);
        add(gestures, label("Hold your pet for half a second and let go for a picnic. You can also drag it to the table on the left. After eating, your pet will relax until you tap it.", 15, MUTED, false), 7, WRAP);
        add(gestures, label("Drop or toss your pet into the little house on the right to hide it. Tap Show in the notification or Resume here to bring it back.", 15, MUTED, false), 8, WRAP);
        toggle(gestures,"Keep controls notification visible",PetService.KEEP_NOTIFICATION,true);
        add(gestures,label("Restore the pet controls after you swipe them away. Turn this off or press Stop to dismiss them.",14,MUTED,false),4,WRAP);
        add(gestures,label("Change the picnic table and house sizes in the Look tab.",14,MUTED,false),4,WRAP);
        notifications = button("Notification settings", SAND, INK, v ->
            settings(new Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, getPackageName())));
        add(gestures, notifications, 12, WRAP);
        LinearLayout about = card(panel);
        add(about, label("PitterPat for Android · 0.4.5", 17, INK, true), 0, WRAP);
        add(about, label("Android port by Abdulwahab Fanar",15,PINE,true),6,WRAP);
        add(about, button("Wh0ba/PitterPat-Android  ↗", MINT, PINE, v ->
            settings(new Intent(Intent.ACTION_VIEW, Uri.parse("https://github.com/Wh0ba/PitterPat-Android")))), 10, WRAP);
        add(about, label("Unofficial port of Pitterpat by RephlexZero and contributors. The desktop project provides its own releases and OBS support. This Android build stays offline.",14,MUTED,false),6,WRAP);
        add(about, button("Original project  ↗", MINT, PINE, v ->
            settings(new Intent(Intent.ACTION_VIEW, Uri.parse("https://github.com/RephlexZero/pitterpat")))), 12, WRAP);
        add(about, button("Desktop releases  ↗", SAND, INK, v ->
            settings(new Intent(Intent.ACTION_VIEW, Uri.parse("https://github.com/RephlexZero/pitterpat/releases")))), 8, WRAP);
        add(about, button("GPL v3 license", PAPER, PINE, v -> {
            try (java.io.InputStream stream = getAssets().open("LICENSE.txt");
                 java.util.Scanner scanner = new java.util.Scanner(stream,"UTF-8")) {
                new AlertDialog.Builder(this).setTitle("GPL v3").setMessage(scanner.useDelimiter("\\A").next())
                    .setPositiveButton("Done",null).show();
            } catch (java.io.IOException e) { message("The license is included in the source package."); }
        }), 8, WRAP);
    }

    @Override public boolean dispatchTouchEvent(MotionEvent e) {
        PetService.touch(e);
        return super.dispatchTouchEvent(e);
    }

    private float previewOpacity(int value) {
        boolean head=prefs.getBoolean(PetService.HEAD_ONLY,true);
        return OverlayOpacity.effective(value,Build.VERSION.SDK_INT>=31,head,head,OverlayOpacity.maximum(this));
    }
    private void preview(int value) {
        measure.setText(value + " dp");
    }

    private boolean following() {
        AccessibilityManager manager = getSystemService(AccessibilityManager.class);
        for (AccessibilityServiceInfo info : manager.getEnabledAccessibilityServiceList(AccessibilityServiceInfo.FEEDBACK_ALL_MASK)) {
            if (getPackageName().equals(info.getResolveInfo().serviceInfo.packageName)) return true;
        }
        return false;
    }

    private void accessibility() {
        Intent intent = new Intent(Settings.ACTION_ACCESSIBILITY_SETTINGS);
        if (following()) { settings(intent); return; }
        new AlertDialog.Builder(this)
            .setTitle("Allow following in other apps?")
            .setMessage("Android Accessibility can read screen content. PitterPat uses the bounds of clicked controls to move your pet. It does not save or send your activity.\n\nTo opt in, select PitterPat touch follow in Accessibility settings and turn it on. You can turn it off there anytime.")
            .setNegativeButton("Cancel", null)
            .setPositiveButton("Open settings", (dialog, which) -> settings(intent)).show();
    }

    private void settings(Intent intent) {
        try { startActivity(intent); }
        catch (RuntimeException e) { message("Open this option in Android Settings."); }
    }

    private void startOrShow() {
        if (PetService.isRunning() && Settings.canDrawOverlays(this)) {
            launch(PetService.ACTION_SHOW);
            return;
        }
        awaitingStart = true;
        if (Settings.canDrawOverlays(this)) { askNotifications(); return; }
        try {
            startActivityForResult(new Intent(Settings.ACTION_MANAGE_OVERLAY_PERMISSION,
                Uri.parse("package:" + getPackageName())), OVERLAY);
        } catch (RuntimeException e) {
            awaitingStart = false;
            message("Allow PitterPat to display over other apps in Android Settings.");
        }
    }

    @Override protected void onSaveInstanceState(Bundle out) {
        out.putBoolean("pending", awaitingStart);
        out.putInt("tab",tab);
        super.onSaveInstanceState(out);
    }

    @Override protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        if (request == OVERLAY && awaitingStart) {
            if (Settings.canDrawOverlays(this)) askNotifications();
            else { awaitingStart = false; message("Display over other apps is required to start."); }
        }
    }

    private void askNotifications() {
        if (Build.VERSION.SDK_INT >= 33 &&
            checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED &&
            !prefs.getBoolean("askedAlerts", false)) {
            prefs.edit().putBoolean("askedAlerts", true).apply();
            requestPermissions(new String[]{Manifest.permission.POST_NOTIFICATIONS}, ALERTS);
        } else launch(PetService.ACTION_START);
    }

    @Override public void onRequestPermissionsResult(int request, String[] names, int[] results) {
        super.onRequestPermissionsResult(request, names, results);
        if (request == ALERTS && awaitingStart) launch(PetService.ACTION_START);
    }

    private void launch(String action) {
        awaitingStart = false;
        try { startForegroundService(new Intent(this, PetService.class).setAction(action)); }
        catch (RuntimeException e) { message("Android could not start the overlay. Check permissions and try again."); }
    }

    @Override protected void onResume() {
        super.onResume();
        if (!PetService.isRunning() && prefs.getBoolean("running", false))
            prefs.edit().putBoolean("running", false).putBoolean("hidden", false).apply();
        prefs.registerOnSharedPreferenceChangeListener(this);
        refresh();
    }

    @Override protected void onPause() {
        prefs.unregisterOnSharedPreferenceChangeListener(this);
        super.onPause();
    }

    @Override public void onSharedPreferenceChanged(SharedPreferences shared, String key) {
        if ("running".equals(key) || "hidden".equals(key) || "paused".equals(key)) refresh();
        if(PetService.HEAD_ONLY.equals(key) || OverlayOpacity.KEY.equals(key))
            cat.setAlpha(previewOpacity(prefs.getInt(OverlayOpacity.KEY,OverlayOpacity.DEFAULT)));
    }

    private boolean isActive() { return PetService.isRunning() && Settings.canDrawOverlays(this); }
    private boolean isHidden() { return prefs.getBoolean("hidden", false) || prefs.getBoolean("paused", false); }

    private void refresh() {
        boolean active = isActive();
        boolean hidden = active && isHidden();
        boolean paused = active && prefs.getBoolean("paused", false);
        state.setText(paused ? "Paused" : hidden ? "Hidden" : active ? "Active" : "Off");
        state.setBackground(round(active && !hidden ? MINT : SAND, 24));
        primary.setText(paused ? "Resume" : hidden ? "Bring back pet" : active ? "Pause" : "Start overlay");
        stop.setVisibility(active ? View.VISIBLE : View.GONE);
        hint.setText(!Settings.canDrawOverlays(this) ? "Allow display over other apps to keep your pet on screen."
            : hidden ? "Tap Resume or use Show in the notification."
            : active ? "Hold for a picnic. Drag or toss your pet to the house to hide it."
            : "Your pet will stay on screen when you switch apps.");
        if (follow != null) follow.setText(following() ? "Following on  ·  Manage" : "Set up following");
        if (notifications != null)
            notifications.setVisibility(View.VISIBLE);
    }

    private void message(String text) { Toast.makeText(this, text, Toast.LENGTH_LONG).show(); }
    private int dp(int value) { return Math.round(value * getResources().getDisplayMetrics().density); }
    private GradientDrawable round(int color, int radius) {
        GradientDrawable bg = new GradientDrawable();
        bg.setColor(color);
        bg.setCornerRadius(dp(radius));
        return bg;
    }
    private LinearLayout column() {
        LinearLayout panel = new LinearLayout(this);
        panel.setOrientation(LinearLayout.VERTICAL);
        return panel;
    }
    private LinearLayout row(LinearLayout parent, int top) {
        LinearLayout line = new LinearLayout(this);
        line.setGravity(Gravity.CENTER_VERTICAL);
        add(parent, line, top, WRAP);
        return line;
    }
    private LinearLayout card(LinearLayout page) {
        LinearLayout box = column();
        box.setBackground(round(Color.WHITE, 20));
        box.setPadding(dp(18), dp(16), dp(18), dp(14));
        add(page, box, 14, WRAP);
        return box;
    }
    private void add(LinearLayout parent, View view, int top, int height) {
        LinearLayout.LayoutParams lp = new LinearLayout.LayoutParams(FILL, height);
        lp.topMargin = dp(top);
        parent.addView(view, lp);
    }
    private TextView label(String text, int size, int color, boolean bold) {
        TextView v = new TextView(this);
        v.setText(text);
        v.setTextSize(size);
        v.setTextColor(color);
        v.setLineSpacing(0, 1.08f);
        if (bold) v.setTypeface(Typeface.DEFAULT_BOLD);
        return v;
    }
    private Button button(String title, int bg, int fg, View.OnClickListener action) {
        Button b = new Button(this);
        b.setAllCaps(false);
        b.setText(title);
        b.setTextSize(16);
        b.setTextColor(fg);
        b.setTypeface(Typeface.DEFAULT_BOLD);
        b.setMinHeight(dp(50));
        b.setPadding(dp(16), dp(10), dp(16), dp(10));
        b.setBackground(new RippleDrawable(ColorStateList.valueOf(0x26000000), round(bg, 16), null));
        b.setStateListAnimator(null);
        b.setOnClickListener(action);
        return b;
    }

    private final class Meadow extends View {
        final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
        Meadow() { super(MainActivity.this); }
        @Override protected void onDraw(Canvas c) {
            int w = getWidth(), h = getHeight();
            paint.setColor(0xfffffbdf);
            c.drawCircle(.79f*w, .27f*h, dp(23), paint);
            paint.setColor(0xffb7d6b7);
            c.drawOval(.16f*w, .51f*h, 1.55f*w, 1.65f*h, paint);
            paint.setColor(0xffd3e6bb);
            c.drawOval(-.57f*w, .58f*h, 1.06f*w, 1.64f*h, paint);
            paint.setColor(0x24295842);
            c.drawOval(.5f*w-dp(38), .674f*h, .5f*w+dp(38), .736f*h, paint);
            flower(c, .83f*w, .79f*h);
            flower(c, .9f*w, .72f*h);
            flower(c, .13f*w, .68f*h);
        }
        private void flower(Canvas c, float x, float y) {
            paint.setColor(PAPER);
            for (int i = 0; i < 5; i++) {
                double a = 2*Math.PI*i/5;
                c.drawCircle(x+dp(4)*(float)Math.cos(a), y+dp(4)*(float)Math.sin(a), dp(3), paint);
            }
            paint.setColor(0xffe69837);
            c.drawCircle(x, y, dp(2), paint);
        }
    }
}
