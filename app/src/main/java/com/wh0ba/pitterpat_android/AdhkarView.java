package com.wh0ba.pitterpat_android;

import android.content.Context;
import android.content.SharedPreferences;
import android.graphics.Canvas;
import android.graphics.Color;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.Typeface;
import android.text.Layout;
import android.text.StaticLayout;
import android.text.TextDirectionHeuristics;
import android.text.TextPaint;
import android.util.TypedValue;
import android.view.View;

/** Coat-colored, noninteractive speech bubble using Android's Arabic/RTL shaper. */
final class AdhkarView extends View {
    static final String ENABLED="adhkar", SIZE="adhkar_size", INTERVAL="adhkar_interval";
    static final int SIZE_MIN=12, SIZE_DEFAULT=22, SIZE_MAX=48;
    static final String[] PHRASES={"سبحان الله","الحمدلله","استغفر الله"};
    private static final java.util.Map<Integer,Long> PALETTES=new java.util.HashMap<>();
    private final StaticLayout outline, fill;
    private final int padding, tailHeight, margin;
    private final float density;
    private final Paint bubblePaint=new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Path bubble=new Path();
    final int captionWidth,captionHeight;
    final int coatColor,textColor,edgeColor;
    final String phrase;
    private float tailX;

    private static synchronized long palette(int species,int coat) {
        int key=species*256+coat;
        Long cached=PALETTES.get(key);
        if(cached!=null) return cached;
        long value=Engine.coatPalette(species,coat);
        if(value<0) value=(0xfbc58fL<<24)|0xefa063;
        PALETTES.put(key,value);
        return value;
    }
    private static double linear(int value) {
        double x=value/255.0;
        return x<=.04045?x/12.92:Math.pow((x+.055)/1.055,2.4);
    }
    static double contrast(int a,int b) {
        double l1=.2126*linear(Color.red(a))+.7152*linear(Color.green(a))+.0722*linear(Color.blue(a));
        double l2=.2126*linear(Color.red(b))+.7152*linear(Color.green(b))+.0722*linear(Color.blue(b));
        return (Math.max(l1,l2)+.05)/(Math.min(l1,l2)+.05);
    }
    static int opposite(int base) {
        float[] hsv=new float[3];
        Color.colorToHSV(base,hsv);
        float hue=(hsv[0]+180f)%360f;
        float saturation=Math.max(.28f,Math.min(.85f,hsv[1]));
        int dark=Color.HSVToColor(new float[]{hue,saturation,.075f});
        int light=Color.HSVToColor(new float[]{hue,Math.min(.25f,saturation),1f});
        int result=contrast(base,dark)>contrast(base,light)?dark:light;
        if(contrast(base,result)<4.5)
            result=contrast(base,Color.BLACK)>contrast(base,Color.WHITE)?Color.BLACK:Color.WHITE;
        return result;
    }

    AdhkarView(Context context,String phrase,int sizeSp,int maxWidth) {
        super(context);
        this.phrase=phrase;
        setImportantForAccessibility(IMPORTANT_FOR_ACCESSIBILITY_NO_HIDE_DESCENDANTS);
        SharedPreferences prefs=context.getSharedPreferences("pet",0);
        long palette=palette(SpeciesChoice.selected(prefs),SpeciesChoice.coat(prefs));
        coatColor=0xff000000|(int)((palette>>>24)&0xffffff);
        int coatEdge=0xff000000|(int)(palette&0xffffff);
        textColor=opposite(coatColor);
        edgeColor=contrast(coatColor,coatEdge)>=1.6?coatEdge:textColor;
        density=getResources().getDisplayMetrics().density;
        margin=Math.max(2,Math.round(2*density));
        padding=Math.max(margin+3,Math.round(9*density));
        tailHeight=Math.max(4,Math.round(8*density));
        float textSize=TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_SP,
            Math.max(SIZE_MIN,Math.min(SIZE_MAX,sizeSp)),getResources().getDisplayMetrics());
        TextPaint front=new TextPaint(Paint.ANTI_ALIAS_FLAG|Paint.SUBPIXEL_TEXT_FLAG);
        front.setTypeface(Typeface.DEFAULT_BOLD);
        front.setTextSize(textSize);
        front.setColor(textColor);
        TextPaint border=new TextPaint(front);
        border.setStyle(Paint.Style.STROKE);
        border.setStrokeJoin(Paint.Join.ROUND);
        border.setStrokeWidth(Math.max(density,textSize*.06f));
        border.setColor(coatColor);
        int width=Math.max(1,Math.min(maxWidth-2*padding,(int)Math.ceil(Layout.getDesiredWidth(phrase,front))+2));
        outline=layout(phrase,border,width);
        fill=layout(phrase,front,width);
        captionWidth=width+2*padding;
        captionHeight=fill.getHeight()+2*padding+tailHeight;
        tailX=captionWidth*.5f;
    }
    private static StaticLayout layout(String phrase,TextPaint paint,int width) {
        return StaticLayout.Builder.obtain(phrase,0,phrase.length(),paint,width)
            .setTextDirection(TextDirectionHeuristics.RTL).setAlignment(Layout.Alignment.ALIGN_CENTER)
            .setIncludePad(true).build();
    }
    void pointTailAt(float x) {
        if(Math.abs(x-tailX)>=.5f) { tailX=x; invalidate(); }
    }
    @Override protected void onDraw(Canvas canvas) {
        float l=margin,t=margin,r=captionWidth-margin,b=captionHeight-tailHeight-margin;
        float radius=Math.min(12*density,Math.min((r-l)*.2f,(b-t)*.45f));
        float half=Math.min(6*density,(r-l)*.12f);
        float tail=Math.max(l+radius+half,Math.min(r-radius-half,tailX));
        bubble.reset();
        bubble.moveTo(l+radius,t);
        bubble.lineTo(r-radius,t); bubble.quadTo(r,t,r,t+radius);
        bubble.lineTo(r,b-radius); bubble.quadTo(r,b,r-radius,b);
        bubble.lineTo(tail+half,b); bubble.lineTo(tail,captionHeight-margin);
        bubble.lineTo(tail-half,b); bubble.lineTo(l+radius,b);
        bubble.quadTo(l,b,l,b-radius); bubble.lineTo(l,t+radius);
        bubble.quadTo(l,t,l+radius,t); bubble.close();
        bubblePaint.setStyle(Paint.Style.FILL); bubblePaint.setColor(coatColor);
        canvas.drawPath(bubble,bubblePaint);
        bubblePaint.setStyle(Paint.Style.STROKE); bubblePaint.setStrokeJoin(Paint.Join.ROUND);
        bubblePaint.setStrokeWidth(Math.max(1.5f,1.7f*density)); bubblePaint.setColor(edgeColor);
        canvas.drawPath(bubble,bubblePaint);
        canvas.save();
        canvas.translate(padding,padding);
        outline.draw(canvas);
        fill.draw(canvas);
        canvas.restore();
    }
}
