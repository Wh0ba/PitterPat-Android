package com.wh0ba.pitterpat_android;
import org.junit.*;
import org.junit.runner.RunWith;
import org.robolectric.*;
import org.robolectric.annotation.Config;
import android.view.*;
import android.widget.*;
import org.robolectric.shadows.ShadowAlertDialog;
@RunWith(RobolectricTestRunner.class)
@Config(sdk=36, manifest=Config.NONE)
public class UiCheck {
 View search(View root, String word) {
  if(root instanceof TextView && ((TextView)root).getText().toString().contains(word)) return root;
  if(root instanceof ViewGroup) {
   ViewGroup group=(ViewGroup)root;
   for(int i=0;i<group.getChildCount();i++) {
    View found=search(group.getChildAt(i),word);
    if(found!=null) return found;
   }
  }
  return null;
 }
 GridView grid(View v) {
  if(v instanceof GridView) return (GridView)v;
  if(v instanceof ViewGroup) {
   ViewGroup group=(ViewGroup)v;
   for(int i=0;i<group.getChildCount();i++) {
    GridView found=grid(group.getChildAt(i));
    if(found!=null)return found;
   }
  }
  return null;
 }
 EditText input(View v) {
  if(v instanceof EditText) return (EditText)v;
  if(v instanceof ViewGroup) {
   ViewGroup group=(ViewGroup)v;
   for(int i=0;i<group.getChildCount();i++) {
    EditText found=input(group.getChildAt(i));
    if(found!=null)return found;
   }
  }
  return null;
 }
 private View findDescription(View root,String desc) {
  if(desc.contentEquals(root.getContentDescription()==null?"":root.getContentDescription())) return root;
  if(root instanceof ViewGroup) for(int i=0;i<((ViewGroup)root).getChildCount();i++) {
   View found=findDescription(((ViewGroup)root).getChildAt(i),desc);
   if(found!=null) return found;
  }
  return null;
 }
 private void drag(SeekBar bar,int value) {
  SeekBar.OnSeekBarChangeListener listener=org.robolectric.Shadows.shadowOf(bar).getOnSeekBarChangeListener();
  listener.onStartTrackingTouch(bar);
  bar.setProgress(value);
  listener.onProgressChanged(bar,value,true);
  listener.onStopTrackingTouch(bar);
 }
 @Test public void opacitySliderPersistsRequestedValue() {
  android.content.SharedPreferences p=RuntimeEnvironment.getApplication().getSharedPreferences("pet",0);
  p.edit().remove(OverlayOpacity.KEY).commit();
  try(var a=Robolectric.buildActivity(MainActivity.class).setup()) {
   View view=a.get().findViewById(android.R.id.content);
   SeekBar slider=(SeekBar)findDescription(view,"Pet opacity in %");
   Assert.assertNotNull(slider);
   Assert.assertEquals(100,slider.getProgress());
   drag(slider,63);
   Assert.assertEquals(63,p.getInt(OverlayOpacity.KEY,0));
   Assert.assertNotNull(search(view,"63 %"));
   Assert.assertNotNull(search(view,"Actual overlay:"));
  }
 }
 @Test public void headOnlyModeEnabledByDefaultAndConfigurable() {
  android.content.SharedPreferences p=RuntimeEnvironment.getApplication().getSharedPreferences("pet",0);
  p.edit().remove(PetService.HEAD_ONLY).commit();
  try(var a=Robolectric.buildActivity(MainActivity.class).setup()) {
   View view=a.get().findViewById(android.R.id.content);
   search(view,"Setup").performClick();
   CompoundButton toggle=(CompoundButton)search(view,"Head-only touch (body tap-through)");
   Assert.assertNotNull(toggle);
   Assert.assertTrue(toggle.isChecked());
   toggle.setChecked(false);
   Assert.assertFalse(p.getBoolean(PetService.HEAD_ONLY,true));
   toggle.setChecked(true);
   Assert.assertTrue(p.getBoolean(PetService.HEAD_ONLY,false));
  }
 }
 @Test public void roamingDurationSliderPersists() {
  android.content.SharedPreferences p=RuntimeEnvironment.getApplication().getSharedPreferences("pet",0);
  p.edit().remove(Roam.SECONDS).commit();
  try(var a=Robolectric.buildActivity(MainActivity.class).setup()) {
   View view=a.get().findViewById(android.R.id.content);
   search(view,"Motion").performClick();
   SeekBar slider=(SeekBar)findDescription(view,"Roaming duration in sec");
   Assert.assertNotNull(slider);
   Assert.assertEquals(30,slider.getProgress());
   drag(slider,89);
   Assert.assertEquals(89,p.getInt(Roam.SECONDS,0));
   Assert.assertNotNull(search(view,"89 sec"));
   Assert.assertNotNull(search(view,"Double-tap to roam"));
  }
 }
 @Test public void visibleFurnitureAndAdhkarSizeControls() {
  android.content.SharedPreferences p=RuntimeEnvironment.getApplication().getSharedPreferences("pet",0);
  p.edit().remove(PicnicView.TABLE_SIZE).remove(PicnicView.HOUSE_SIZE).remove(AdhkarView.SIZE).commit();
  try(var a=Robolectric.buildActivity(MainActivity.class).setup()) {
   View view=a.get().findViewById(android.R.id.content);
   SeekBar table=(SeekBar)findDescription(view,"Picnic table size in dp");
   SeekBar home=(SeekBar)findDescription(view,"House size in dp");
   Assert.assertNotNull(table);
   Assert.assertNotNull(home);
   Assert.assertEquals(PicnicView.TABLE_DEFAULT,table.getProgress());
   Assert.assertEquals(PicnicView.HOUSE_DEFAULT,home.getProgress());
   drag(table,52); drag(home,44);
   Assert.assertEquals(52,p.getInt(PicnicView.TABLE_SIZE,0));
   Assert.assertEquals(44,p.getInt(PicnicView.HOUSE_SIZE,0));
   Assert.assertNotNull(search(view,"52 dp"));
   Assert.assertNotNull(search(view,"44 dp"));
   float density=a.get().getResources().getDisplayMetrics().density;
   Assert.assertEquals(Math.round(52*density),findDescription(view,"Picnic table, drop to feed").getLayoutParams().width);
   Assert.assertEquals(Math.round(44*density),findDescription(view,"House, drop to hide").getLayoutParams().width);
   search(view,"Setup").performClick();
   SeekBar text=(SeekBar)findDescription(view,"Adhkar text size in sp");
   Assert.assertNotNull(text);
   Assert.assertEquals(AdhkarView.SIZE_DEFAULT,text.getProgress());
   drag(text,34);
   Assert.assertEquals(34,p.getInt(AdhkarView.SIZE,0));
   Assert.assertNotNull(search(view,"34 sp"));
   Assert.assertNotNull(search(view,"Keep controls notification visible"));
   search(view,"Look").performClick();
   Assert.assertEquals(52,((SeekBar)findDescription(view,"Picnic table size in dp")).getProgress());
   Assert.assertEquals(44,((SeekBar)findDescription(view,"House size in dp")).getProgress());
  }
 }
 @Test public void migrateRemovedSpeciesWithoutRenumbering() {
  android.content.SharedPreferences p=RuntimeEnvironment.getApplication().getSharedPreferences("pet",0);
  p.edit().putInt("species",22).putInt("coat",3).commit();
  Assert.assertEquals(0,SpeciesChoice.selected(p));
  Assert.assertEquals(0,SpeciesChoice.coat(p));
  try(var a=Robolectric.buildActivity(MainActivity.class).setup()){
   Assert.assertEquals(0,p.getInt("species",-1));
   Assert.assertEquals(0,p.getInt("coat",-1));
   View view=a.get().findViewById(android.R.id.content);
   Assert.assertNotNull(search(view,"Cat"));
   search(view,"Choose pet").performClick();
   var d=ShadowAlertDialog.getLatestAlertDialog();
   GridView g=grid(d.getWindow().getDecorView());
   input(d.getWindow().getDecorView()).setText("pig");
   Assert.assertEquals(0,g.getCount());
   d.dismiss();
  }
  p.edit().putInt("species",23).putInt("coat",2).commit();
  SpeciesChoice.migrate(p);
  Assert.assertEquals(23,p.getInt("species",-1));
  Assert.assertEquals(2,p.getInt("coat",-1));
 }
 @Test public void launch() {
  try(var a=Robolectric.buildActivity(MainActivity.class).setup()){
   View view=a.get().findViewById(android.R.id.content);
   search(view,"Choose pet").performClick();
   var d=ShadowAlertDialog.getLatestAlertDialog();
   GridView g=grid(d.getWindow().getDecorView());
   Assert.assertEquals(49,g.getCount());
   for(int i=0;i<49;i++) {
    View row=g.getAdapter().getView(i,null,g);
    Assert.assertNotNull(row);
    Assert.assertNotEquals(22L,g.getAdapter().getItemId(i));
    Assert.assertNull(search(row,"Pig"));
   }
   // Row 22 is the first pet after the removed native ID.
   Assert.assertEquals(23L,g.getAdapter().getItemId(22));
   g.performItemClick(null,22,23);
   Assert.assertEquals(23,a.get().getSharedPreferences("pet",0).getInt("species",-1));
   Assert.assertNotNull(search(view,"Sheep"));
   search(view,"Choose pet").performClick();
   d=ShadowAlertDialog.getLatestAlertDialog();
   g=grid(d.getWindow().getDecorView());
   g.performItemClick(null,48,49);
   Assert.assertNotNull(search(view,"Pufferfish"));
   for(String tab:new String[]{"Tricks","Setup","Motion","Look"}) search(view,tab).performClick();
   search(view,"Surprise me").performClick();
  }
 }
}
