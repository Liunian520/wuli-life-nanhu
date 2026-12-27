// Coordinates in the painted mesh's rest frame, independent of camera and UV seams.
uniform mat4 WorldToNaiwa;
// Closed eyelids, mouth opening, local units per pixel at unit depth, sharpness.
uniform vec4 Portrait;

float coverage(float d, float w) {
    return 1.0-smoothstep(-w, w, d);
}

vec3 naiwaColor(vec3 p, vec3 painted, float pixel, out float sparkle) {
    sparkle=0.0;
    // Retain the painted albedo. Limit the contrast boost to avoid bright UV seams.
    float sharpen=Portrait.w*(1.0-smoothstep(0.028,0.095,pixel));
    if(sharpen>0.01 && v_solid<0.001) {
        vec2 d=vec2(1.35/2048.0,0.0);
        vec3 blur=0.25*(texture2D(Texture,v_uv+d).rgb+texture2D(Texture,v_uv-d).rgb+
                        texture2D(Texture,v_uv+d.yx).rgb+texture2D(Texture,v_uv-d.yx).rgb);
        painted+=clamp((painted-blur)*0.86,vec3(-0.034),vec3(0.034))*sharpen;
    }
    vec3 base=mix(painted,v_col.rgb,v_solid);
    if(v_col.a>0.1) return base;
    float aa=clamp(pixel*0.68,0.004,0.14);
    // Keep the original belly tones; refine the cream/gold transition on
    // the breathing surface, with a wider filter for distant silhouettes.
    if(p.y>9.6 && p.y<19.5 && p.z>0.7) {
        float y=(p.y-14.61)/3.78;
        vec2 st=vec2(p.x/(5.18-0.94*y),y);
        float d=(length(st)-1.0)*3.78;
        float edge=coverage(abs(d)-0.30,0.37)*smoothstep(0.82,1.95,p.z);
        vec3 cream=mix(vec3(0.749,0.687,0.568),vec3(0.905,0.875,0.798),smoothstep(10.4,16.6,p.y));
        vec3 gold=mix(vec3(0.774,0.621,0.315),vec3(0.905,0.811,0.444),smoothstep(10.3,18.8,p.y));
        base=mix(base,mix(gold,cream,coverage(d,0.074+aa)),edge*0.93);
    }
    if(p.y<21.5 || p.z<0.85 || p.y>25.8) return base;
    float side=sign(p.x-0.035);
    vec3 q=vec3(abs(p.x-0.035),p.y,p.z)-vec3(1.59,24.16,2.15);
    // Tangents follow the outward tilt of the model's two eye sockets.
    vec2 eye=vec2(dot(q,vec3(0.774,0.,-0.633)),dot(q,vec3(-0.216,0.940,-0.264)));
    float radius=length(eye);
    if(dot(q,q)<1.44) {
        vec3 lid=mix(vec3(0.830,0.743,0.444),vec3(0.922,0.883,0.505),smoothstep(23.35,24.85,p.y));
        base=mix(base,lid,coverage(radius-0.822,0.159));
        float rim=coverage(radius-0.682,0.027+aa);
        float shut=Portrait.x;
        vec2 irisUV=eye/vec2(0.655,0.652);
        float r=length(irisUV);
        float iris=coverage(r-0.994,0.023+aa*1.45);
        if(r<1.32) {
            float a=atan(eye.y,eye.x+0.00001);
            float fibers=(sin(a*43.0+sin(19.0*a)+r*2.5)+0.55*sin(74.0*a-r*5.0))
                       *(1.0-smoothstep(0.015,0.054,pixel));
            vec3 green=mix(vec3(0.298,0.443,0.198),vec3(0.668,0.765,0.364),
                           clamp(0.51-irisUV.y*0.39+0.068*fibers,0.0,1.0));
            green*=1.0-0.41*smoothstep(0.75,0.99,r);
            vec2 pupilUV=eye+vec2(0.087,0.095);
            float pupil=coverage(length(pupilUV)-0.338,aa+0.015);
            vec3 color=mix(green,vec3(0.032,0.057,0.038),pupil);
            // Small, asymmetric sky reflections. They disappear with closed eyes.
            vec2 glint=vec2(pupilUV.x*side,pupilUV.y);
            float gleam=coverage(length(glint-vec2(-0.126,0.159))-0.070,aa+0.009);
            gleam+=0.48*coverage(length(glint-vec2(0.055,0.233))-0.031,aa+0.005);
            sparkle=(gleam+0.12*smoothstep(0.03,0.30,eye.y)*(1.0-smoothstep(0.30,0.55,eye.y)))*iris*(1.0-shut);
            color=mix(vec3(0.249,0.301,0.115),color,iris);
            float line=coverage(abs(eye.y-0.18*eye.x*eye.x)-0.038,aa+0.012);
            color=mix(color,mix(lid,vec3(0.23,0.16,0.07),line),shut);
            base=mix(base,color,rim);
        }
    }
    if(p.z>2.4 && abs(p.x)<1.67 && p.y<23.75) {
        float x=p.x-0.015;
        float lip=p.y-22.725-0.082*x*x;
        float open=Portrait.y;
        float shape=1.0-pow(min(abs(x)/1.10,1.0),2.0);
        float width=0.061*shape+open*sqrt(shape);
        float end=abs(x)-1.10;
        float border=max(abs(lip)-width,end);
        float blend=coverage(max(abs(lip)-0.19-open,end-0.13),0.16);
        vec3 skin=mix(vec3(0.784,0.626,0.338),vec3(0.851,0.762,0.431),smoothstep(22.1,23.55,p.y));
        base=mix(base,skin,blend*0.90);
        base+=vec3(0.059,0.046,0.024)*coverage(abs(lip+width+0.045)-0.021,aa+0.045)*shape;
        vec3 inside=mix(vec3(0.172,0.075,0.033),vec3(0.47,0.138,0.100),
                        smoothstep(0.15,0.6,-lip)*smoothstep(0.15,0.45,open));
        base=mix(base,inside,coverage(border,aa+0.018)*smoothstep(0.,0.22,shape));
    }
    return base;
}
