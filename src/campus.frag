#version 100
#ifdef GL_OES_standard_derivatives
#extension GL_OES_standard_derivatives : enable
#endif
precision highp float;
#include "light/look.glsl"
varying vec3 P;
varying vec4 C;
varying vec3 ST;
varying vec3 N;
varying vec2 lightUv;
varying vec3 clip;
varying float Ruin;
uniform sampler2D Grain;
uniform sampler2D Dynamic;
uniform sampler2D Shadow;
uniform sampler2D Leaves;
uniform sampler2D Reflection;
uniform sampler2D Rear;
uniform vec4 WakeA;
uniform vec4 WakeB;
uniform vec4 WakeC;
uniform vec4 Flow;
uniform vec4 Entry;
uniform vec4 View;
uniform vec4 Player;
uniform vec4 FootL;
uniform vec4 FootR;
uniform vec4 CarContact; // xy chassis centre, zw unit forward
uniform float Mood;
uniform float Weather; // 0 clear, 1 overcast, 2 rain
uniform vec4 Sun; // xyz points to the sun, y=1. w enables close surface detail.
uniform float Thermal;
vec3 thermal_ramp(float h){
 h=clamp(h,0.,1.);
 vec3 c0=vec3(.028,.044,.135);
 vec3 c1=vec3(.068,.125,.285);
 vec3 c2=vec3(.165,.270,.455);
 vec3 c3=vec3(.72,.21,.22);
 vec3 c4=vec3(.98,.46,.08);
 vec3 c5=vec3(1.,.86,.34);
 if(h<.28) return mix(c0,c1,h/.28);
 if(h<.52) return mix(c1,c2,(h-.28)/.24);
 if(h<.68) return mix(c2,c3,(h-.52)/.16);
 if(h<.85) return mix(c3,c4,(h-.68)/.17);
 return mix(c4,c5,(h-.85)/.15);
}
vec3 apply_thermal(vec3 col,vec3 eye,float dist,vec3 nrm,float ruin,float hotspot,float is_sky){
 if(is_sky>.5){
  float luma=dot(col,vec3(.299,.587,.114));
  float ray_y=clamp(eye.y/max(.001,dist),0.,1.);
  vec3 sky_th=mix(vec3(.068,.108,.220),vec3(.022,.034,.100),smoothstep(0.,.55,ray_y));
  sky_th+=vec3(.035,.055,.105)*smoothstep(.35,.85,luma);
  return mix(col,sky_th,Thermal);
 }
 float luma=dot(col,vec3(.299,.587,.114));
 float depth_tone=1.-smoothstep(18.,380.,dist);
 float rim=0.;
 if(dot(nrm,nrm)>.001){
  vec3 nn=normalize(nrm);
  vec3 vv=-eye/max(.001,dist);
  rim=pow(1.-clamp(abs(dot(nn,vv)),0.,1.),2.4);
 }
 float cold_h=clamp(.06+luma*.34+depth_tone*.10+rim*.16,0.,.54);
 float fire_pulse=1.0+.28*sin(View.w*7.2+P.x*.37+P.z*.31);
 float fire=smoothstep(.04,.85,ruin)*(.58+.42*fire_pulse);
 float heat=max(cold_h,clamp(max(fire*.96,hotspot),0.,1.));
 vec3 th=thermal_ramp(heat);
 // Crisp subtle silhouette edge highlight on cold architectural edges.
 th+=vec3(.06,.11,.19)*rim*(1.-fire);
 // Subtle warm ember glow along mid-collapse cracks.
 th+=vec3(1.,.42,.10)*smoothstep(.08,.55,ruin)*(1.-smoothstep(.75,1.,ruin))*.26;
 return mix(col,th,Thermal);
}
// Discrete material IDs must not change with the mip level at a boundary.
float noise(vec2 p){return texture2D(Grain,p/512.,-12.).r;}
float wake(vec4 bird,vec2 p){
 vec2 delta=p-bird.xy;
 float back=-dot(delta,bird.zw);
 float side=abs(dot(delta,vec2(bird.w,-bird.z)));
 float v=side-.105-.39*back;
 float trail=smoothstep(-.09,.19,back)*(1.-smoothstep(.45,1.58,back));
 float wave=sin(v*91.)*exp(-13.*abs(v))*trail;
 float r=length(delta*1.3);
 return wave+sin(r*44.-View.w*5.)*.41*exp(-2.1*r);
}
float tile(vec2 st,float edge){
 vec2 w=abs(fract(st)-.5);
 return smoothstep(.5-edge,.5,max(w.x,w.y));
}
// Filter narrow joints by their projected footprint. Evaluate derivatives
// before fract or the tile boundary itself would select the coarsest width.
float jointMask(vec2 st,vec2 footprint,float edge){
 vec2 d=abs(fract(st+.5)-.5);
 vec2 width=clamp(footprint,vec2(edge),vec2(1.));
 vec2 reach=.5*(width+edge);
 vec2 line=(clamp(reach-d,vec2(0.),vec2(edge))+max(reach+d-1.,vec2(0.)))/width;
 return line.x+line.y-line.x*line.y;
}
// Integrate glass tint and the binary light state independently. Never
// threshold an interpolated value as a pane edge sweeps across a pixel.
vec2 paneSample(vec2 id){
 float v=noise(id*4.3);
 return vec2(v,step(.76,v));
}
vec2 paneCoverage(vec2 pane,vec2 span){
 vec2 id=floor(pane);
 vec2 q=fract(pane)-.5;
 vec2 w=clamp(span,vec2(.0001),vec2(1.));
 vec2 blend=max(vec2(0.),.5-(.5-abs(q))/w);
 vec2 a=paneSample(id);
 if(blend.x+blend.y==0.)return a;
 vec2 side=sign(q);
 return mix(mix(a,paneSample(id+vec2(side.x,0.)),blend.x),
            mix(paneSample(id+vec2(0.,side.y)),paneSample(id+side),blend.x),blend.y);
}
// Area coverage of the per-block colour. Only visit a neighbour when
// this pixel actually straddles a joint. Offset alternate paving rows.
float blockRow(float x,float y,float factor,float width){
 float q=fract(x)-.5;
 vec2 id=vec2(floor(x),y);
 float a=noise(id*factor);
 float w=.5-(.5-abs(q))/width;
 if(w<=0.)return a;
 return mix(a,noise((id+vec2(sign(q),0.))*factor),w);
}
float blockTone(vec2 grid,vec2 span,float factor,float stagger){
 float y=floor(grid.y);
 float q=fract(grid.y)-.5;
 vec2 width=clamp(span,vec2(.0001),vec2(1.));
 float shift=mod(y,2.)*stagger;
 float a=blockRow(grid.x+shift,y,factor,width.x);
 float w=.5-(.5-abs(q))/width.y;
 if(w<=0.)return a;
 return mix(a,blockRow(grid.x+stagger-shift,y+sign(q),factor,width.x),w);
}
// Exact box-filtered coverage of a stripe. Narrow inlays retain their
// projected area even if the footprint is wider than the entire stripe.
float stripe(float d,float halfWidth,float pixel){
 float w=max(.00001,pixel);
 return clamp((halfWidth+.5*w-abs(d))/w,0.,min(1.,2.*halfWidth/w));
}
vec3 squareStone(vec2 p,vec2 span,vec3 stone){
 // The event court has large, shallow-contrast diagonal fields inside
 // a finer square grid. Both patterns meet the same side walk at x=36.
 vec2 q=vec2(abs(p.x),p.y+125.);
 float court=stripe(q.x,36.,span.x)*stripe(q.y,54.,span.y);
 vec2 d=abs(mod(q+vec2(0.,18.),36.)-18.);
 float diamond=stripe(d.x+d.y,18.,span.x+span.y);
 vec3 field=mix(vec3(.779,.709,.643),vec3(.851,.804,.746),diamond);
 field*=1.-.064*jointMask(q/9.,span/9.,.024);
 // The northern flag court has a checker of light and honey-coloured
 // granite blocks. Filter both axes before the squares go subpixel.
 float north=stripe(q.x,25.,span.x)*stripe(p.y+195.75,12.25,span.y);
 vec2 check=abs(mod(vec2(q.x,p.y+195.75)+1.2,4.8)-2.4);
 float a=stripe(check.x,1.2,span.x), b=stripe(check.y,1.2,span.y);
 float checker=mix(a+b-2.*a*b,.5,smoothstep(2.,4.8,max(span.x,span.y)));
 vec3 walk=mix(stone,vec3(.819,.733,.631),checker*north);
 vec2 band=abs(mod(vec2(q.x-36.,q.y)+4.,8.)-4.);
 float grid=max(stripe(band.x,.24,span.x),stripe(band.y,.24,span.y));
 walk*=1.-.16*grid*(1.-north);
 return mix(walk,field,court);
}
// Filter visibility, never packed RG heights. Read baked root and
// foundation contact from blue in the same fetch, including in the rain.
vec2 visibility(vec2 texel,float offset,float bias){
 vec3 h=texture2D(Shadow,(texel+.5)/2048.).rgb;
 float gap=dot(h.rg,vec2(100.,100./255.))-(P.y+offset);
 float occluded=smoothstep(bias,bias+.114,gap);
 return vec2(1.-occluded,max(h.b,.52*occluded*(1.-smoothstep(.21,.73,gap))));
}
// When raining, Shadow holds vertical world heights, not sun projections.
vec2 uncovered(vec2 texel){
 vec3 map=texture2D(Shadow,(texel+.5)/2048.).rgb;
 float h=dot(map.rg,vec2(100.,100./255.));
 return vec2(1.-step(.12,h)*smoothstep(.15,.55,h-P.y),map.b);
}
vec2 rainAccess(){
 vec2 st=(P.xz/1600.+.5)*2048.-.5;
 vec2 p=floor(st),f=smoothstep(vec2(0.),vec2(1.),fract(st));
 return mix(mix(uncovered(p),uncovered(p+vec2(1.,0.)),f.x),
            mix(uncovered(p+vec2(0.,1.)),uncovered(p+vec2(1.)),f.x),f.y);
}
vec2 shadowLight(float dist){
 // Rain uses the *vertical* roof mask. Do not soften its watershed or
 // misinterpret a covered floor as a directional contact shadow.
 if(Weather>1.)return rainAccess();
 vec2 st=lightUv*2048.-.5;
 vec2 p=floor(st+.5);
 vec2 delta=st-p;
 vec2 stepDir=mix(vec2(-1.),vec2(1.),step(vec2(0.),delta));
 vec2 f=abs(delta);
 // Bias the receiver in geometric-normal space. Bump maps never move
 // shadows. Clamp the receiver slope on nearly sun-parallel walls.
 float den=dot(N,Sun.xyz);
 vec2 grad=clamp(-N.xz*(1600./2048.)*sign(den)/max(abs(den),.16),vec2(-1.8),vec2(1.8));
 float bias=Look.bias+Look.normalBias*(1.-clamp(abs(den)*inversesqrt(dot(Sun.xyz,Sun.xyz)),0.,1.));
 float y=-dot(grad,delta);
 vec2 dx=vec2(stepDir.x,0.),dy=vec2(0.,stepDir.y);
 vec2 g=grad*stepDir;
 vec2 a=visibility(p,y,bias);
 vec2 b=visibility(p+dx,y+g.x,bias);
 vec2 c=visibility(p+dy,y+g.y,bias);
 vec2 d=visibility(p+dx+dy,y+g.x+g.y,bias);
 vec2 filtered=mix(mix(a,b,f.x),mix(c,d,f.x),f.y);
 // Quadratic B-spline PCF. Reuse all four inside taps. The outer weight
 // vanishes as the closest texel changes, so there is no grid pop.
 if(Sun.w>.5 && dist<Look.softRange){
    vec2 lo=.5*(.5-f)*(.5-f), hi=lo+f, mid=.75-f*f;
    vec2 row0=lo.x*visibility(p-dx,y-g.x,bias)+mid.x*a+hi.x*b;
    vec2 row1=lo.x*visibility(p-dx+dy,y-g.x+g.y,bias)+mid.x*c+hi.x*d;
    vec2 row2=lo.x*visibility(p-dx-dy,y-g.x-g.y,bias)
             +mid.x*visibility(p-dy,y-g.y,bias)+hi.x*visibility(p+dx-dy,y+g.x-g.y,bias);
    float weight=1.-smoothstep(.55*Look.softRange,Look.softRange,dist);
    filtered=mix(filtered,lo.y*row2+mid.y*row0+hi.y*row1,weight);
 }
 return filtered;
}
vec3 sky(vec3 ray){
 vec3 sun=normalize(Sun.xyz);
 float a=max(0.,dot(ray,sun));
 vec3 horizon=Mood<0.5?vec3(.96,.79,.70):(Mood<1.5?vec3(.82,.90,.96):vec3(.96,.83,.88));
 vec3 zenith=Mood<0.5?vec3(.24,.38,.66):(Mood<1.5?vec3(.19,.48,.82):vec3(.42,.56,.78));
 vec3 cloud_col=Mood<0.5?vec3(1.,.91,.83):(Mood<1.5?vec3(1.,.99,.97):vec3(1.,.93,.96));
 vec3 sun_col=Mood<0.5?vec3(1.,.78,.42):(Mood<1.5?vec3(1.,.94,.76):vec3(1.,.86,.74));
 if(Mood>2.5){
    horizon=vec3(.76,.88,.97);zenith=vec3(.11,.46,.84);
    cloud_col=vec3(.96,.99,1.);sun_col=vec3(1.,.99,.92);
 }else if(Mood>1.5){
    horizon=vec3(.99,.865,.77);zenith=vec3(.33,.58,.83);
 }
 vec3 hue=mix(horizon,zenith,smoothstep(-.06,.56,ray.y));
 vec2 u=ray.xz*35./max(.035,ray.y+.06)+vec2(View.w*.45,0.);
 float f=texture2D(Grain,u/512.).g*.64+texture2D(Grain,u/169.).g*.26
        +texture2D(Grain,u/57.).g*.10;
 float cloud=smoothstep(.46,.69,f)*smoothstep(.02,.16,ray.y);
 vec3 vapour=mix(cloud_col,zenith,.23*smoothstep(.52,.78,f)*(1.-a));
 // The reflected sun follows the same cloud-attenuated disc as the dome.
 if(Weather>0.){
    float rain=max(0.,Weather-1.);
    vec3 edge=mix(vec3(.84,.876,.90),vec3(.65,.73,.775),rain);
    vec3 top=mix(vec3(.57,.66,.76),vec3(.32,.41,.52),rain);
    vec3 clouded=mix(edge,top+.26*(f-.37),smoothstep(-.04,.55,ray.y));
    clouded+=sun_col*(.04+.16*pow(a,4.))*(1.-.45*rain);
    if(Weather>=1.)return clouded;
    return mix(mix(hue,vapour,.84*cloud)+sun_col*solarHalo(a,1.-.64*cloud,sun_col),clouded,Weather);
 }
 return mix(hue,vapour,.84*cloud)+sun_col*solarHalo(a,1.-.64*cloud,sun_col);
}
// Repeating right angles at the woven end of each green shade.
float keyFret(vec2 p) {
 vec2 a=abs(p-.5);
 float outer=max(a.x,a.y);
 float d=abs(outer-.43);
 if(p.x<.16 && p.y<.3)d=1.;
 d=min(d,max(abs(p.y-.25),abs(p.x-.41)-.34));
 d=min(d,max(abs(p.x-.75),abs(p.y-.50)-.25));
 d=min(d,max(abs(p.y-.75),abs(p.x-.50)-.25));
 d=min(d,max(abs(p.x-.25),abs(p.y-.585)-.165));
 d=min(d,max(abs(p.y-.42),abs(p.x-.414)-.164));
 d=min(d,max(abs(p.x-.58),abs(p.y-.5)-.08));
 return 1.-smoothstep(.038,.060,d);
}
// Use the existing world projection, including its handedness. Project the
// gradient into the tangent plane so slopes and reversed quads shade alike.
vec3 perturb(vec3 n, vec2 gradient){
 vec3 u=abs(n.y)>.55 || abs(n.x)<=.5 ? vec3(1.,0.,0.) : vec3(0.,0.,1.);
 vec3 v=abs(n.y)>.55 ? vec3(0.,0.,1.) : vec3(0.,1.,0.);
 vec3 g=u*gradient.x+v*gradient.y;
 vec3 q=n+(g-n*dot(g,n));
 return q*inversesqrt(max(.0001,dot(q,q)));
}
// A filtered slope at each side of the same mortar lines as the colour pass.
vec2 jointSlope(vec2 st,vec2 span,float width){
 vec2 d=fract(st+.5)-.5;
 vec2 w=vec2(width)+span*.55;
 return sign(d)*smoothstep(vec2(0.),w*.48,abs(d))*
        (1.-smoothstep(w*.48,w,abs(d)))*(1.-smoothstep(vec2(.015),vec2(.12),span));
}
float fifth(float a){float s=a*a;return s*s*a;}
// Split the diffuse pigment and the reflected sky. A rough surface sees
// a broader horizon, with a much wider and dimmer lobe under direct light.
vec3 finishLight(vec3 lit,vec3 pigment,vec3 n,vec3 ray,vec3 sun,vec3 key,vec3 fill,
                 float shade,float rough,float metal,float envAmount){
 float nv=clamp(dot(n,-ray),.001,1.);
 float nl=max(0.,dot(n,sun));
 vec3 reflected=reflect(ray,n);
 float width=.11+.69*rough;
 vec3 earth=vec3(.235,.235,.196)+.055*key;
 vec3 env=mix(earth,fill*1.24,smoothstep(-width,width,reflected.y));
 vec3 f0=mix(vec3(.04),pigment*.86,metal);
 vec3 f=f0+(max(vec3(1.-rough),f0)-f0)*fifth(1.-nv);
 vec3 color=mix(lit,env*f+lit*(1.-metal)*(1.-f),envAmount);
 if(nl>0. && shade>.001) {
    vec3 h=sun-ray;
    h*=inversesqrt(max(.0001,dot(h,h)));
    float nh=clamp(dot(n,h),0.,1.);
    float vh=clamp(dot(-ray,h),0.,1.);
    float a=rough*rough;
    float d=1.-nh*nh*(1.-a*a);
    float distribution=a*a/max(.00001,d*d);
    float k=.5*a;
    float vis=.25/(mix(nv,1.,k)*mix(nl,1.,k));
    vec3 spec=(f0+(1.-f0)*fifth(1.-vh))*distribution*vis*nl;
    // Preserve the colour of the highlight at subpixel solar angles.
    color+=key*shade*spec/(1.+1.18*max(spec.x,max(spec.y,spec.z)));
 }
 return color;
}

// One expanding pair of crests per jittered cell. Maximum radius is
// smaller than the centre margin, so rings never clip at the cell edge.
// xy perturbs reflection normals, z is the short-lived bright impact.
vec3 impact(vec2 p,float clock,float blur){
 vec2 cell=floor(p);
 vec3 r=fract(cell.xyx*vec3(.1031,.11369,.13787));
 r+=dot(r,r.yzx+19.19);
 r=fract((r.xxy+r.yzz)*r.zyx);
 vec2 d=fract(p)-(.31+.38*r.xy);
 float age=fract(clock*(1.18+.54*r.y)+r.z);
 float radius=length(d);
 float t=radius-(.166+.139*r.x)*age;
 float width=.011+blur*.75;
 float crest=(1.-smoothstep(.0,width,abs(t)))-.55*(1.-smoothstep(.0,width,abs(t+.052)));
 float fade=(.45+.55*r.y)*(1.-smoothstep(.14,.84,age))*(1.-smoothstep(.012,.077,blur));
 return vec3(d*(crest/max(.005,radius)),max(crest,0.)+.58*(1.-smoothstep(.0,.07,radius+age*.56)))*fade;
}
vec3 shower(vec2 p,float dist,vec2 footprint){
 if(dist>18. || (Sun.w<.5 && dist>8.))return vec3(0.);
 float blur=.48*max(footprint.x,footprint.y);
 vec3 a=impact(p*1.15,View.w,blur*1.15);
 if(Sun.w<.5)return a*(1.-smoothstep(4.,8.,dist));
 vec3 b=impact(mat2(.96,.72,-.72,.96)*p+31.,View.w+.37,blur*1.2);
 return (a+b)*(1.-smoothstep(8.,18.,dist));
}
// The lake and level paving share one scene reflection. Blur the
// silhouettes through the water film and use diffuse sky on high terraces.
vec3 rainReflection(vec3 ray, vec2 wave, float pool){
 vec3 haze=mix(vec3(.68,.76,.81),vec3(.39,.50,.61),smoothstep(.04,.84,ray.y));
 if(Player.z<.5 || Thermal>.98 || abs(P.y-.024)>.55)return haze;
 vec2 st=.5+.5*clip.xy/clip.z*vec2(1.,-1.);
 vec2 grit=texture2D(Grain,P.xz*vec2(.36,.72)).ba-.5;
 vec2 ripple=grit*vec2(.006,.038)+wave*vec2(.009,.026);
 vec2 q=st+ripple*(1.-pool*.48);
 vec2 blur=vec2(.002,.006)*(1.5-pool);
 vec3 reflected=texture2D(Reflection,clamp(q,.001,.999)).rgb*.50
               +texture2D(Reflection,clamp(q+blur,.001,.999)).rgb*.25
               +texture2D(Reflection,clamp(q-blur,.001,.999)).rgb*.25;
 float level=1.-smoothstep(.07,.55,abs(P.y-.024));
 return mix(haze,reflected,(.67+.28*pool)*level);
}
// Submerged pass. The swimmer, bed and surface share the same distance
// extinction. Reuse the existing grain texture and phase the light in metres.
vec3 belowLake(float kind){
 vec3 delta=P-View.xyz;
 float d=length(delta);
 vec3 ray=delta/max(.001,d);
 float daylight=1.-.17*Flow.z;
 vec3 fog=vec3(.045,.206,.236);
 vec2 uv=P.xz+P.y*vec2(.33,.16);
 vec2 phase=uv*vec2(2.8,3.2)+View.w*vec2(1.1,-.73);
 float warp=sin(phase.x+.6*sin(phase.y))+sin(phase.y+.73*sin(phase.x));
 float band=1.-smoothstep(.02,.29,abs(warp));
 float grain=texture2D(Grain,uv*.14+warp*.008).r;
 float shafts=.5+.5*sin(1.12*uv.x+.39*uv.y+sin(uv.y*.67+View.w*.22));
 vec3 color;
 if(kind>92.5){
   // A reflected patch of sky above and a thinner glint below.
   vec2 q=ST.xy*2.-1.;
   float r2=dot(q,q);
   if(r2>1.) discard;
   float rim=smoothstep(.49,.97,r2);
   float glint=1.-smoothstep(.005,.055,dot(q-vec2(-.38,.52),q-vec2(-.38,.52)));
   // Preserve the actual basin/actor through the transparent center. This
   // opaque depth pass needs neither a sorted alpha pass nor a scene copy.
   if(r2<.57+.07*q.y && glint<.08) discard;
   color=mix(vec3(.085,.32,.36),vec3(.58,.89,.93),rim*.84);
   color+=vec3(.82,.87,.86)*glint+vec3(.23,.4,.42)*max(0.,-q.y)*rim;
 }else if(kind>91.5){
   // Bright overhead window, fading to total internal reflection at the rim.
   float windowLight=smoothstep(.60,.78,ray.y+.053*warp);
   color=mix(vec3(.08,.34,.36),vec3(.52,.81,.76),windowLight);
   color+=vec3(.09,.14,.12)*(band+grain-.36);
 }else if(kind>90.5){
   float shadow=1.-.37*exp(-1.6*dot(P.xz-Flow.xy,P.xz-Flow.xy));
   vec2 slopeUV=vec2(P.x+P.z*.42,P.z-P.y*1.1);
   float sand=texture2D(Grain,slopeUV*.053).g;
   color=mix(vec3(.12,.27,.23),vec3(.52,.52,.32),.46*grain+.54*sand);
   color*=shadow*(.92+.52*band+.16*warp)*(.77+.23*abs(N.y));
 }else{
   vec3 n=normalize(N+vec3(.0001));
   float key=.76+.35*max(dot(n,normalize(vec3(.35,1.,-.22))),0.);
   float rim=pow(max(0.,1.-abs(dot(n,ray))),3.);
   color=C.rgb*vec3(.76,1.06,1.07)*(key+.12*band)+vec3(.14,.32,.31)*rim;
 }
 float light=daylight*(.77+.23*exp(.32*min(P.y,0.)));
 float haze=smoothstep(0.,4.,d)*(1.-smoothstep(7.,15.,d));
 return mix(fog,color*light,exp(-max(0.,d-1.65)*vec3(.26,.175,.16)))+haze*vec3(.017,.059,.053)*shafts;
}
void main(){
 float t=ST.z;
 if(Flow.w<0.){ gl_FragColor=vec4(belowLake(t),1.); return; }
 vec3 base=C.rgb;
 if(t>5.5 && t<6.5){
  vec4 leaf=texture2D(Leaves,ST.xy,-.7);
  if(t>6.15){
   if(leaf.g<.43)discard;
   base=mix(base*vec3(.68,.36,.38),base*1.14,leaf.b);
  }else{
   if(leaf.a<.46)discard;
   base*=.43+leaf.r*.86;
  }
 }
 // The invasion boss has its own textured pass. Keep the coarse proxy
 // for shadow and water reflection passes without drawing it over the skin.
 if(t < -76.5) discard;
 if(t < -62.5 && t > -64.5){
    vec3 clothColor=base;
    if(t < -63.5) {
       float u=ST.x;
       float v=ST.y;
       float mark=keyFret(vec2(u,v*6.05));
       clothColor*=.94+.025*cos(u*45.)+.022*sin(u*23.);
       clothColor=mix(clothColor,vec3(.86,.97,.85),.53*mark+.57*v*v+.13);
       clothColor*=1.-.072*smoothstep(.477,.497,abs(u-.5));
    } else {
       clothColor*=1.-.156*length(ST.xy-.5);
    }
    gl_FragColor=vec4(displayColor(clothColor),1.);
    return;
 }
 vec3 eye=P-View.xyz;
 float dist=length(eye);
 vec3 ray=eye/max(.001,dist);
 // E-bike moulded trim, instrument LEDs and convex mirrors.
 if(t>32.5){
    vec3 rear=Player.w < -1.5 ? mix(vec3(.42,.59,.62),vec3(.76,.87,.91),ST.y) : texture2D(Rear,ST.xy).rgb;
    vec3 col=displayColor(rear*vec3(.91,.97,1.)+vec3(.038,.055,.07));
    if(Thermal>0.001) col=apply_thermal(col,eye,dist,N,0.,0.0,0.);
    gl_FragColor=vec4(col,1.);
    return;
 }
 if(t>31.5){
    vec3 col=displayColor(base);
    if(Thermal>0.001) col=apply_thermal(col,eye,dist,N,0.,0.78,0.);
    gl_FragColor=vec4(col,1.);
    return;
 }
 if(t>30.5){
    vec3 normal=normalize(N);
    float rim=pow(1.-clamp(abs(dot(normal,ray)),0.,1.),3.);
    vec3 bounce=reflect(ray,normal);
    float sun=max(0.,dot(bounce,normalize(Sun.xyz)));
    vec3 shell=base*(.66+.18*normal.y+.26*max(0.,dot(normal,normalize(Sun.xyz))));
    shell+=vec3(.85,.92,.97)*(.04+.16*rim+.29*pow(sun,38.)*shadowLight(dist).x);
    shell=displayColor(shell);
    if(Thermal>0.001) shell=apply_thermal(shell,eye,dist,normal,0.,0.42,0.);
    gl_FragColor=vec4(shell,1.);
    return;
 }
 if(t>14.5 && t<15.5){
    vec3 col=displayColor(vec3(1.,.967,.84)*max(.96,lampPower(Mood)));
    if(Thermal>0.001) col=apply_thermal(col,eye,dist,N,0.,0.92,0.);
    gl_FragColor=vec4(col,1.);
    return;
 }
 if(t>8.5 && t<9.5){
    vec3 col=displaySky(sky(ray),Mood,Weather);
    if(Thermal>0.001) col=apply_thermal(col,eye,dist,vec3(0.),0.,0.,1.);
    gl_FragColor=vec4(col,1.);
    return;
 }
 vec2 p=P.xz;
 float fade=1.-smoothstep(13.,78.,dist);
 vec2 uv=abs(N.y)>.55?p:vec2(abs(N.x)>.5?P.z:P.x,P.y);
#ifdef GL_OES_standard_derivatives
 vec2 footprint=fwidth(uv);
#else
 vec2 footprint=vec2(dist*.0015/max(.10,abs(dot(ray,N))));
#endif
 vec3 pattern=texture2D(Grain,uv*.115).rgb-.5;
 // Subpixel ground grain and grout shimmer at grazing angles.
 float groundDetail=fade*smoothstep(.025,.23,abs(ray.y));
 float grain=pattern.r*mix(fade,groundDetail,step(.8,abs(N.y)));
 float broad=pattern.g*mix(1.,.26,smoothstep(75.,280.,dist));
 // RG are shared with Grain; BA encode the two signed normal components.
 // Resolve material coverage before applying any directional light.
 vec2 bevelSlope=vec2(0.);
 float recess=0.;
 float film=0.;
 float paneMask=0.;
 vec2 shadow=shadowLight(dist);
 float shade=shadow.x;
 if(P.y>.15 && abs(t-6.)>.01 && abs(t-10.)>.01 && abs(N.y)<.55){
    // Back off self-shadowing on vertical faces at oblique angles.
    vec3 wall=N*inversesqrt(max(dot(N,N),.0001));
    // Quads can be wound either way. Use the visible side for daylight.
    if(dot(wall,ray)>0.)wall=-wall;
    float facing=dot(wall,normalize(Sun.xyz));
    shade=mix(shade,1.,.23*smoothstep(.08,.65,facing));
    float foot=1.-smoothstep(.15,1.65,P.y);
    base*=1.-.74*Look.contact*foot*fade;
 }
 if(t>29.5){
    film=1.;
 }else if(t>29.125){
    // Pale and rose glazed fragments on the open arches. Fade grout
    // before it becomes subpixel on distant or grazing surfaces.
    vec2 chips=uv*vec2(21.,23.);
    chips+=vec2(.16*sin(chips.y*1.6),.19*sin(chips.x*1.31));
    float resolve=1.-smoothstep(.009,.045,max(footprint.x,footprint.y));
    vec2 edge=abs(fract(chips)-.5);
    float grout=smoothstep(.41,.49,max(edge.x,edge.y));
    base*=1.+.55*(noise(floor(chips))-.5)*resolve+.11*grain;
    base=mix(base,vec3(.88,.86,.81),.49*grout*resolve);
 }else if(t>28.5){
    vec2 rock=vec2(P.x*.44-P.z*.9,P.y);
    float strata=noise(rock*vec2(36.,83.))-.5;
    float quartz=noise(rock*504.)-.5;
    float grit=noise(rock*142.)-.5;
    base*=1.+(.29*strata+.29*grit+.37*quartz)*fade+.16*grain;
    base*=.76+.24*smoothstep(.35,1.53,P.y);
 }else if(t>27.5){
    // Standing seams run from the lantern to the eaves, one group per sheet.
    float seam=1.-smoothstep(.006,.026,min(ST.x,1.-ST.x));
    float detail=1.-smoothstep(65.,245.,dist);
    base*=1.+.17*broad+.12*grain+.019*cos(6.283*ST.x)+detail*(.037*cos(18.85*ST.x)-.14*seam);
 }else if(t>26.5){
    vec2 net=ST.xy*vec2(abs(N.x)>.6?10.:39.,abs(N.y)>.6?4.:13.);
    if(tile(net,.065)<.32)discard;
 }else if(t>25.5){
    // Radial mullions and sky reflections on the projecting gym glazing.
    vec3 refl=reflect(ray,normalize(N));
    float skyBand=smoothstep(-.16,.52,refl.y+.05*broad);
    base=mix(base*vec3(.46,.77,.73),vec3(.27,.62,.76),skyBand*.74);
    base+=.09*broad+.035*cos(6.283*ST.x);
    base=mix(base,vec3(.06,.15,.18),.74*(1.-smoothstep(.005,.026,min(ST.x,1.-ST.x))));
 }else if(t>.5 && t<1.5){
    vec2 grid=p*vec2(1.,1.6);
    vec2 span=footprint*vec2(1.,1.6);
    float stone=mix(.5,blockTone(grid,span,3.73,.5),fade);
    grid.x+=mod(floor(grid.y),2.)*.5;
    base=vec3(.715,.701,.670)*(.91+stone*.16+.10*broad+.108*grain);
    float joint=jointMask(grid,span,.034);
    bevelSlope=jointSlope(grid,span,.034)*groundDetail;
    recess=joint*groundDetail;
    float bevel=jointMask(grid+vec2(.012,-.017),span,.035)-joint;
    base*=1.+groundDetail*(.115*bevel-.24*joint);
    base*=1.-.105*smoothstep(.85,.89,fract(p.x*.125+.5))*fade;
    base*=1.+(texture2D(Grain,p*(345./512.)).r-.5)*.105*groundDetail*max(0.,1.-dist*.18);
 }else if((t>1.5 && t<2.5) || t>24.5){
    base=mix(vec3(.164,.254,.123),vec3(.651,.598,.317),.5+1.05*broad+grain*.32);
    if(t>24.5)base=base*vec3(.97,1.17,.82)+vec3(.054,.047,.003);
    base*=.926+.21*grain+.29*(texture2D(Grain,p*.021).g-.5);
    // Mown strips follow broad patches of growth instead of uniform stripes.
    float grass=texture2D(Grain,p*vec2(.006,.009)).g-.5;
    base*=vec3(.97,1.04,.98)+vec3(.14,.055,-.06)*grass;
    base+=.023*abs(sin(p.x*.38+grass*.9+p.y*.09))*(1.-smoothstep(60.,240.,dist));
    base*=1.+(texture2D(Grain,p*(198./512.)).r-.5)*.34*groundDetail*max(0.,1.-dist*.145);
 }else if(t>2.5 && t<3.5){
    // Dyed cycle strips share the aggregate, normals and wet response.
    base=(t>3.125 ? base*.82 : vec3(.303,.305,.312))*(.93+.17*broad+.29*grain);
    float wear=texture2D(Grain,p*.008).g-.5;
    base*=1.+.22*wear+.14*broad-.065*groundDetail*pow(abs(sin(uv.x*1.1)),8.);

 }else if(t>3.5 && t<4.5){
    float depth=C.r*7.96875-2.;
    if(depth<-.63) discard;
    // Capillary waves move across the long wind ripples, with their own velocities.
    float clock=View.w;
    float a=texture2D(Grain,p*vec2(.084,.29)+vec2(.011,.035)*clock).g-.5;
    vec2 across=mat2(.86,.51,-.51,.86)*p;
    float b=texture2D(Grain,across*vec2(.25,1.1)+vec2(.024,-.061)*clock).g-.5;
    float c=sin(across.y*13.+4.*a+clock*2.7+sin(p.x*2.2+clock));
    vec2 slope=vec2(.11*a-.16*b,.25*a+.21*b+.014*c)*(.24+.76*fade);
    vec3 ripples=vec3(0.);
    if(Weather>1. && shade>.5){
      ripples=shower(p,dist,footprint)*(Weather-1.);
      slope+=ripples.xy*.144;
    }
    vec2 r=p-Player.xy;
    float foam=0.;
    float crest=0.;
    if(Flow.z>.01){
      float speed=length(Flow.xy);
      vec2 f=Flow.xy/max(.01,speed);
      float back=-dot(r,f);
      float side=abs(dot(r,vec2(-f.y,f.x)));
      float crossWave=side-Flow.w-max(back,0.)*.31;
      float tail=smoothstep(-.6,.19,back)*(1.-smoothstep(.5,2.8+.33*speed,back));
      float wash=exp(-abs(crossWave)*5.8)*tail*min(1.,speed*.8);
      float radial=length(r);
      crest=Flow.z*(wash*sin(crossWave*23.)+.48*sin(radial*17.-clock*6.)*exp(-1.17*radial));
      foam=wash*(.55+.82*b)*Flow.z;
    }
    if(Entry.w>.0){
      float distToRing=length(p-Entry.xy)-Entry.z*(1.58+Entry.w);
      float ring=Entry.w*exp(-1.64*abs(distToRing)-1.65*Entry.z);
      crest+=ring*sin(distToRing*16.);
      foam+=ring*(.72+.61*b);
    }
    vec3 reflected;
    if(abs(WakeA.x)>.01){
      crest+=.56*(wake(WakeA,p)+wake(WakeB,p)+wake(WakeC,p));
      slope+=crest*vec2(.089,.15);
      vec2 st=.5+.5*clip.xy/clip.z*vec2(1.,-1.);
      vec2 uv=st+slope*vec2(.24,.35)*(.4+.6*fade);
      reflected=texture2D(Reflection,clamp(uv,.001,.999)).rgb;
    }else{
      reflected=mix(vec3(.36,.42,.40),sky(reflect(ray,vec3(0.,1.,0.))),.64);
    }
    vec3 n=normalize(vec3(slope.x,1.,slope.y));
    float fresnel=pow(1.-clamp(dot(n,-ray),0.,1.),4.);
    float column=smoothstep(-.08,3.85,depth+0.13*b);
    vec3 bed=mix(vec3(.38,.39,.268)+.094*grain,vec3(.071,.236,.213)+.06*broad,column);
    base=mix(bed,reflected,(.25+.64*fresnel)*(.48+.52*smoothstep(-.03,.77,depth)));
    float sun=max(0.,dot(reflect(ray,n),normalize(Sun.xyz)));
    vec3 glint=Mood<.5?vec3(1.,.71,.41):(Mood<1.5?vec3(1.,.96,.84):vec3(1.,.82,.74));
    // The wind ripple normal already moves the sun path. Blur the
    // smallest crests at distance, preserving the broader reflection.
    float sheen=.24*pow(sun,98.)+mix(.63,1.8,fade)*pow(sun,mix(320.,870.,fade));
    base+=glint*sheen*shade*mix(1.,.055,min(Weather,1.));
    base+=vec3(.60,.78,.86)*ripples.z*.25;
    base+=vec3(.74,.89,.94)*(.045*a+.064*b+.106*crest+.013*c)*fade;
    base=mix(base,vec3(.83,.948,.94),clamp(foam*(.6+grain),0.,.89));
    base=mix(vec3(.39,.35,.26)+.13*grain,base,smoothstep(-.18,.05,depth+.11*grain));
    shade=mix(shade,1.,.53);
 }else if(t>4.5 && t<5.5){
    vec2 pane=uv*vec2(.71,.88);
    vec2 glassState=paneCoverage(pane,footprint*vec2(.71,.88));
    float delta=glassState.x;
    vec3 n=N*inversesqrt(max(dot(N,N),.0001));
    vec3 bounce=reflect(ray,n);
    float fresnel=pow(1.-clamp(abs(dot(ray,n)),0.,1.),3.);
    vec3 refl=mix(vec3(.095,.154,.17),vec3(.58,.68,.78),smoothstep(-.33,.58,bounce.y+delta*.12));
    // A ground-facing pane must not reflect imaginary clouds below the horizon.
    refl=mix(refl,sky(bounce),(.18+.51*fresnel)*smoothstep(-.1,.22,bounce.y));
    refl=mix(refl,base*.74,.17);
    refl+=.08*broad;
    refl*=.63+.46*delta;
    refl*=1.-.55*jointMask(pane,footprint*vec2(.71,.88),.055)*(1.-smoothstep(48.,155.,dist));
    float warm_glow=(Mood<0.5?.52:(Mood<1.5 || Mood>2.5?0.:.18))*glassState.y;
    base=refl+vec3(.26,.18,.085)*warm_glow;
 }else if(t>9.5 && t<10.5){
    // Fine, low-contrast fibres. Lighting is evaluated once below.
    base*=1.+.066*grain*(1.-smoothstep(1.,8.,dist));
 }else if(t>24.325){
    // Meiling uses individual flagstone geometry, without a second square grid.
    base*=1.+.11*grain+.094*broad;
 }else if(t>23.5){
    // Boxue paving. Retain the individual inlay colours and keep the
    // library's longitudinal joints out of the radial forecourt.
    if(t>24.125)base=squareStone(p,footprint,base);
    vec2 scale=t>24.125?vec2(1./.9):vec2(1.11,1.67);
    vec2 grid=p*scale;
    float stone=blockTone(grid,footprint*scale,2.37,0.)-.5;
    base*=.99+.092*broad+.12*grain+.094*stone*fade;
    bevelSlope=jointSlope(grid,footprint*scale,.027)*groundDetail;
    recess=fade*jointMask(grid,footprint*scale,.027);
    base*=1.-.17*recess;
    float pores=texture2D(Grain,p*.42).g-.5;
    base*=1.+.16*pores*fade-.06*jointMask(grid+.017,footprint*vec2(1.11,1.67),.034)*fade;
 }else if(t>22.5){
    // The horizontal rail and gasket use local window coordinates, so
    // their ends line up at both the straight and curved Boxue piers.
    vec2 q=vec2(fract(ST.x),clamp(ST.y,0.,1.));
#ifdef GL_OES_standard_derivatives
    vec2 span=fwidth(ST.xy);
#else
    vec2 span=footprint*.35;
#endif
    vec2 width=clamp(span,vec2(.015),vec2(1.));
    float bay=floor(C.a*255.+.5);
    vec2 cell=vec2(floor(ST.x)*5.3,bay);
    float part=noise(cell);
    float lamp=step(.74,part);
    float overlap=.5-min(q.x,1.-q.x)/width.x;
    if(overlap>0.){
        float other=noise(cell+vec2(5.3*sign(q.x-.5),0.));
        part=mix(part,other,overlap);
        lamp=mix(lamp,step(.74,other),overlap);
    }
    vec3 bounce=reflect(ray,normalize(N));
    vec3 reflection=mix(vec3(.22,.32,.30),vec3(.57,.72,.8),smoothstep(-.08,.42,bounce.y+.05*broad));
    float rim=pow(1.-clamp(abs(dot(ray,normalize(N))),0.,1.),3.);
    base=mix(base*(.73+.55*part),reflection,.135+.34*rim+.12*part);
    float boxue_glow=(Mood<0.5?.56:(Mood<1.5 || Mood>2.5?0.:.18))*lamp*clamp(.5+(q.y-.20)/width.y,0.,1.);
    base+=vec3(.30,.22,.11)*boxue_glow;
    base*=.70+.30*smoothstep(.0,.14,min(q.x,1.-q.x));
    base*=1.-.29*smoothstep(.74,1.,q.y);
    vec2 bar=vec2(.041,.041/1.6);
    vec2 d=vec2(min(q.x,1.-q.x),abs(q.y-.68));
    vec2 cover=clamp((.5*(width+bar)-d)/width,vec2(0.),min(vec2(1.),bar/width));
    base=mix(vec3(.09,.13,.14),base,(1.-cover.x)*(1.-cover.y));
 }else if(t>21.5){
    // Orthogonal fretwork in the wood-coloured metal screen on the east and west walls.
    // Two by two tiles per panel. Curved elbows and crossings share the
    // same mid-edge anchors so the cuts continue over the panel joints.
    vec2 cell=(uv-vec2(-14.75,15.7))/vec2(1.375,39.85/26.);
    vec2 q=fract(cell)-.5;
    float kind=fract(dot(floor(cell),vec2(.347,.713))+.48*sin(dot(floor(cell),vec2(1.6,.9))));
    q.x*=step(.5,kind)*2.-1.;
    vec2 v=abs(q-.5);
    float bend=length(max(v-.30,vec2(0.)))-.20;
    vec2 w=abs(q+.5);
    float other=length(max(w-.30,vec2(0.)))-.20;
    float line=min(abs(bend),abs(other));
    if(fract(kind*2.)>.77) line=min(abs(q.x),abs(q.y));
    if(fract(kind*6.)>.78) line=min(line,abs(abs(q.x)-.32));
    float cut=(1.-smoothstep(.044,.080,line))*(1.-smoothstep(48.,205.,dist));
    base*=1.06+.16*noise(floor(cell))+.08*grain;
    vec3 glass=mix(vec3(.128,.098,.087),vec3(.36,.51,.61),smoothstep(.42,.81,noise(floor(uv*vec2(1.,1.85)))));
    base=mix(base,glass,cut);
    // The wood-colour finish is far less reflective than the exposed ribbon.
    film=(1.-cut)*.32;
    paneMask=cut;
 }else if(t>15.5){
    vec3 n=normalize(N);
    float sun=dot(n,normalize(Sun.xyz));
    float rim=pow(1.-clamp(abs(dot(n,ray)),0.,1.),3.);
    vec2 local=ST.xy;
    float coat=texture2D(Grain,local*vec2(3.6,1.4)).r-.5;
    if(t>16.5 && t<17.5){
      float bands=cos(109.*local.x+1.25*sin(local.y*28.+local.x*16.));
      base*=1.-smoothstep(.45,.95,bands)*.31;
    }
    if(t>17.5 && t<18.5){
      float line=local.y*142.+.77*sin(local.x*79.)+coat*.33;
      base*=.957+.043*cos(line*6.283);
    }
    if(t>18.5 && t<19.5){
      base=mix(base,vec3(.026,.104,.163),.46+.42*dot(ray,n));
      base+=vec3(.052,.216,.114)*pow(max(.0,sun),5.);
    }
    if(t>19.5 && t<20.5){
      float x=abs(local.x);
      float y=local.y;
      float forehead=cos(435.*(x-.32*y+.002*sin(91.*y)));
      float marks=smoothstep(.27,.91,forehead)*smoothstep(.015,.041,y)*(1.-smoothstep(.028,.049,x));
      float cheek=cos(417.*(y-.34*x+.002*sin(x*107.)));
      marks+=smoothstep(.19,.84,cheek)*smoothstep(.039,.067,x)*(1.-smoothstep(-.012,.014,y));
      base*=1.-marks*.39;
      base=mix(base,vec3(.95,.833,.724),.85*(1.-smoothstep(-.033,.008,y+x*.32)));
    }
    if(t>20.5){
      float band=local.y-.004+.09*local.x;
      base*=1.-.52*(1.-smoothstep(.005,.012,abs(band))) - .37*smoothstep(.032,.053,local.y);
    }
    base*=.814+.284*sun+.093*n.y+.205*coat;
    base+=rim*vec3(.103,.094,.076);
 }else if(t>13.5){
    vec2 bay=uv/vec2(3.6,3.6);
    vec2 q=fract(bay);
    float tint=noise(floor(bay)*9.414);
    vec2 d=abs(q-vec2(.5,.55));
    vec2 width=max(footprint/3.6,vec2(.017,.015));
    vec2 edge=clamp(.5+(vec2(.2985,.3135)-d)/width,0.,1.);
    float pane=edge.x*edge.y;
    float glass=(.29+tint*.38)*(.71+.42*smoothstep(-.2,.7,ray.y));
    vec3 interior=vec3(.55,.705,.76)*glass;
    float dorm_glow=(Mood<0.5?.56:(Mood<1.5 || Mood>2.5?0.:.18))*step(.76,tint);
    interior+=vec3(.32,.23,.12)*dorm_glow;
    interior*=.53+.47*smoothstep(.21,.34,q.y);
    float mullion=clamp(.5+(.0175-d.x)/width.x,0.,min(1.,.035/width.x));
    interior+=.09*mullion*fade;
    vec3 reflected=reflect(ray,N*inversesqrt(max(.001,dot(N,N))));
    float band=smoothstep(-.12,.48,reflected.y+.06*broad);
    interior=mix(interior,vec3(.44,.64,.77),band*(.22+.13*tint));
    base*=.89+.16*noise(floor(bay)*2.34)+.15*broad+.14*grain;
    base*=.91+.09*step(.06,q.y);
    base=mix(base,interior,pane);
    paneMask=pane;
 }else if(t>12.5){
    base*=.60+.84*broad+.44*grain+.47*abs(N.y);
 }else if(t>10.5){
    vec3 bounce=reflect(ray,normalize(N));
    vec3 reflection=sky(bounce);
    float fresnel=pow(1.-clamp(abs(dot(ray,normalize(N))),0.,1.),3.);
    float value=t>11.5?.33:.104;
    base=mix(base,reflection,value+fresnel*.38);
 }else if(t>6.5 && t<7.5){
    vec2 block=uv*vec2(1.15,2.3);
    base*=.95+.065*blockTone(block,footprint*vec2(1.15,2.3),3.17,0.)+.16*grain+.1*broad;
    vec2 span=footprint*vec2(1.15,2.3);
    float joint=jointMask(block,span,.035);
    bevelSlope=jointSlope(block,span,.035)*fade;
    recess=joint*fade;
    float lip=jointMask(block+vec2(.013,-.029),span,.04);
    base*=1.-.21*joint*(.28+.72*fade)+.048*(lip-joint)*fade;
 }else if(t>7.5 && t<8.5){
    base*=.84+.52*broad+.32*grain;
 }else{
    base*=1.+.095*grain+.042*broad;
 }
 bool landscaped=(t>1.5 && t<2.5) || (t>23.5 && t<25.5);
 if(Ruin>0.01){
    float crack=smoothstep(.16,.44,abs(pattern.g));
    float soot=smoothstep(.25,.85,Ruin)*(.38+.42*abs(pattern.r));
    vec3 concrete=mix(vec3(.42,.39,.35),vec3(.20,.18,.17),soot);
    base=mix(base,concrete,Ruin*(.68+.24*grain));
    base*=1.0-crack*Ruin*.38;
    base+=vec3(1.,.42,.12)*Ruin*(1.-Ruin)*2.4*crack;
 }
 // Use the visible side for two-sided meshes. The light vector is
 // exactly the inverse of the projection used by both shadow maps.
 vec3 norm=N*inversesqrt(max(.0001,dot(N,N)));
 if(dot(norm,ray)>0.)norm=-norm;
 vec3 sunlight=normalize(Sun.xyz);
 bool road=t>2.5 && t<3.5;
 bool tileWall=t>6.5 && t<7.5;
 bool rock=t>28.5 && t<29.125;
 bool stone=(t>.5 && t<1.5) || (t>23.5 && t<24.5);
 bool enamel=(t>21.5 && t<22.5)||(t>29.125 && t<29.5);
 bool silver=t>29.5;
 bool hard=road||stone||tileWall||rock||enamel||silver;
 // The palette identifies exposed metal. Paint and masonry stay dielectric.
 float rough=road?Look.mineralRoughness.x:(rock?Look.mineralRoughness.y:
             (tileWall?.61:(silver?Look.finishRoughness.x:(enamel?Look.finishRoughness.y:Look.mineralRoughness.z))));
 float metal=film*Look.metalCoverage;
 float grazing=smoothstep(.045,.36,abs(dot(norm,ray)));
 float micro=fade*grazing*Sun.w;
 if(hard && micro>.002){
    // World-anchored and trilinearly filtered. Only tagged metal surfaces
    // may read metal coverage. Never turn bright mineral grains into metal.
    vec2 scale=silver?vec2(.17,1.42):(road?vec2(.84):vec2(.46));
    vec4 map=texture2D(Grain,uv*scale);
    vec2 slope=(map.ba-vec2(128./255.))*2.;
    float strength=road?.30:(rock?.32:(tileWall?.072:(silver?.048:(enamel?.037:.154))));
    norm=perturb(norm,micro*(slope*strength+.165*bevelSlope));
    rough=clamp(rough+micro*((map.r-.5)*.22+(map.g-.5)*.16)+.18*recess,.24,.98);
    metal*=mix(1.,.90+.18*map.g,micro);
 }
 float wet=0.;
 float pool=0.;
 vec3 drops=vec3(0.);
 if(Weather>1. && norm.y>.87 && (road || stone) && shade>.01){
    // Rain darkens porous paving. Only low patches take a smooth film;
    // retain the joints and keep grass, vertical walls and covered floors dry.
    wet=(Weather-1.)*shade*smoothstep(.87,.993,norm.y);
    float relief=.64*texture2D(Grain,p*.026).g+.36*(.5+broad)+.046*grain;
    pool=smoothstep(.50,.62,relief)*(1.-recess*.74);
    drops=shower(p,dist,footprint)*wet;
    base*=1.-wet*(.26+.155*pool);
    rough=mix(rough,.36-.21*pool,wet);
    norm=normalize(mix(norm,vec3(0.,1.,0.),wet*pool*.82)+vec3(drops.x,0.,drops.y)*.096);
 }
 // Widen subpixel highlights at glancing angles instead of letting
 // narrow specular lobes flicker as the camera crosses the pavement.
 if(hard)rough=max(rough,mix(.16,.46,smoothstep(.035,.42,max(footprint.x,footprint.y))));
 float facing=dot(norm,sunlight);
 float skyWeight=clamp(.5+.5*norm.y,0.,1.);
 float edge=1.-clamp(abs(dot(norm,ray)),0.,1.);
 float fres=edge*edge*edge;
 bool paving=(t>.5 && t<3.5) || (t>23.5 && t<25.5);
 // Apply *after* procedural materials replace the incoming vertex
 // colour. Otherwise grass and paving silently lose all baked contact.
 if((paving || (abs(t)<.5 && P.y<.16)) && norm.y>.72){
    base*=1.-Look.contact*shadow.y*(1.-smoothstep(45.,145.,dist));
 }
 bool cloth=t>9.5 && t<10.5;
 bool leaf=t>5.5 && t<6.5;
 bool glass=(t>4.5 && t<5.5)||(t>10.5 && t<12.5)||(t>22.5 && t<23.5)||(t>25.5 && t<26.5);
 if(P.y<.09 || landscaped || (paving && norm.y>.65)){
    vec2 v=p-Player.xy;
    float radius=Player.w<0.?3.:26.;
    if(Player.z>.5 && dot(v,v)<radius*radius && (t<9.5 || landscaped || paving)){
      // Project the receiver as well as the caster on sloped terrain.
      float texel=2.*radius/1024.;
      vec2 origin=floor(Player.xy/texel+.5)*texel;
      vec2 coord=(p-origin-P.y*(Weather>1.?vec2(0.):Sun.xz))/(2.*radius)+.5;
      float silhouette=texture2D(Dynamic,coord).r;
      if(dist<40.){
        vec2 d=vec2(.84,.32)/1024.;
        vec2 e=vec2(-d.y,d.x);
        float soft=texture2D(Dynamic,coord+d).r+texture2D(Dynamic,coord-d).r
                  +texture2D(Dynamic,coord+e).r+texture2D(Dynamic,coord-e).r;
        silhouette=mix(silhouette,.25*soft,.72*(1.-smoothstep(24.,40.,dist)));
      }
      float opacity=(t>3.5 && t<4.5)?.19:.94;
      shade*=1.-silhouette*opacity*(1.-smoothstep(.81*radius,.97*radius,length(v)));
    }
    if(Player.w>0. && dist<36.){
      // Player.xy tracks the shadow camera, not the actor. Anchor the
      // short-range ambient occlusion to the actual soles in world space.
      if(FootL.w+FootR.w>0. && norm.y>.6 && abs(P.y-FootL.z)<.15){
        vec2 dl=p-FootL.xy, dr=p-FootR.xy;
        float prox=min(dot(dl,dl),dot(dr,dr));
        if(prox<1.){
          // A lifted foot loses its soft lobe as well as the tight one.
          vec2 r2=vec2(dot(dl,dl),dot(dr,dr));
          vec2 weights=vec2(FootL.w,FootR.w);
          float contact=dot(weights,1.64*exp(-r2*66.)+.59*exp(-r2*8.));
          base*=1.-min(.62,Look.contact*contact)*(1.-smoothstep(.065,.15,abs(P.y-FootL.z)));
        }
      }else if(Player.w>1. && norm.y>.6){
         vec2 car=p-CarContact.xy;
         if(dot(car,car)<9.){
           vec2 q=vec2(dot(car,CarContact.zw),dot(car,vec2(-CarContact.w,CarContact.z)));
           base*=1.-1.72*Look.contact*exp(-dot(q*q,vec2(.39,1.84)));
         }
      }
    }
 }
 // Cool diffuse sky, a restrained warm ground return and one sun shared
 // by the sky dome, static height map, moving silhouettes and reflections.
 vec3 cool=Mood<.5?vec3(.536,.593,.725):(Mood<1.5?vec3(.585,.673,.79):vec3(.68,.662,.776));
 vec3 key=Mood<.5?vec3(.94,.645,.38):(Mood<1.5?vec3(.721,.61,.45):vec3(.62,.46,.4));
 vec3 warm=Mood<.5?vec3(1.,.765,.521):(Mood<1.5?vec3(1.,.954,.87):vec3(1.,.842,.79));
 if(Mood>2.5){
    cool=vec3(.605,.696,.81);key=vec3(.666,.635,.567);warm=vec3(1.,.988,.95);
 }
 if(Weather>0.){
    float rain=max(0.,Weather-1.);
    vec3 skyFill=mix(vec3(.772,.821,.888),vec3(.594,.687,.766),rain);
    // Warm low-angle light still filters through a grey cloud deck.
    vec3 tint=Mood<.5?vec3(.072,.002,-.036):(Mood<1.5?vec3(.035,.008,-.021):
              (Mood<2.5?vec3(.052,.013,.014):vec3(-.008,.02,.042)));
    float cover=min(Weather,1.);
    cool=mix(cool,mix(skyFill,cool,.18)+tint,cover);
    key*=mix(1.,mix(.42,.26,rain),cover);
    warm=mix(warm,skyFill,.71*cover);
    shade=mix(shade,mix(.42,1.,shade),cover);
 }
 // Separate cool sky irradiance from the warmer ground return.
 vec3 bounce=mix(Look.groundFill*vec3(.488,.428,.381),Look.skyFill*cool,.24+.76*skyWeight);
 key*=Look.key;
 float direct=max(0.,facing);
 if(leaf){
    direct=.32+.53*abs(facing);
    base+=base*vec3(.43,.29,.06)*mix(1.,.2,min(Weather,1.))*shade*max(-facing,0.)*max(dot(ray,sunlight),0.);
 }
 vec3 light=bounce+key*shade*direct;
 if(glass || (t>3.5 && t<4.5))light=mix(light,vec3(1.),.56);
 vec3 result=base*light;
 if(cloth){
    // Grazing cloth fibres catch skylight even on dark clothing. The
    // warm component faces the sun and disappears in cast shadow.
    vec3 rim=mix(cool,warm,shade*direct*mix(.76,.2,min(Weather,1.)));
    result+=Look.rim*rim*fres*(.25+.75*skyWeight)*(.78+.62*base);
 }else if(glass || paneMask>.001){
    vec3 bounceRay=reflect(ray,norm);
    float spec=max(dot(bounceRay,sunlight),0.);
    float mask=glass?1.:paneMask;
    float band=smoothstep(-.16,.38,bounceRay.y);
    vec3 env=mix(vec3(.12,.164,.15),cool*1.12,band);
    result=mix(result,env,mask*(.057+.30*fres)*(.57+.43*shade));
    result+=warm*mask*shade*direct*mix(1.,.145,min(Weather,1.))*(.14*pow(spec,63.)+.68*pow(spec,344.));
 }
 if(hard && (Sun.w>.5 || silver || enamel)){
    float amount=silver?.88:(enamel?.64*(1.-paneMask):(road?.34:.49));
    result=finishLight(result,base,norm,ray,sunlight,warm,cool,shade*(1.-paneMask)*mix(1.,.25,min(Weather,1.)),rough,metal,amount);
 }
 if(wet>.01){
    vec3 reflection=rainReflection(reflect(ray,norm),drops.xy,pool);
    float filmWeight=wet*(.08+.27*pool+(.29+.26*pool)*fres);
    result=mix(result,reflection,filmWeight);
    result+=vec3(.64,.78,.89)*drops.z*(.084+.165*pool);
 }
 // Diffuse skylight under the library roof. The exterior shadow map
 // alone would treat this whole court as a closed concrete slab.
 vec2 hall=abs(P.xz+vec2(3.25,1.));
 if(P.y>5.41 && ((hall.x<19. && hall.y<34.4 && P.y<25.55) || (hall.x<37.6 && hall.y<32.25 && P.y<10.405))){
    float well=(1.-smoothstep(7.,14.5,abs(P.x+3.25)))*(1.-smoothstep(11.,22.,abs(P.z+1.)));
    vec3 room=vec3(.88,.892,.89)+well*vec3(.054,.094,.085);
    room+=vec3(.054,.076,.09)*smoothstep(28.,37.5,hall.x);
    result=mix(result,base*room,.72);
    if(t < -64.5 && t > -65.5){
       vec2 q=abs(ST.xy*2.-1.);
       float falloff=1.-smoothstep(.22,1.,max(q.x,q.y));
       if(falloff<.025)discard;
       result=vec3(.606,.636,.622)*(1.-.325*falloff);
    }
    if(P.y>9.96 && abs(N.y)>.94 && abs(P.y-10.2)<.06)result*=1.19;
    if(t>14.5 && t<15.5)result=vec3(.996,1.,.968);
 }
 // Atmosphere is part of scene light. Map it exactly once, before
 // the thermal palette and outside the HUD / interface pass.
 float fog=airFog(dist,View.y,P.y,Weather);
 result=displayColor(mix(result,airColor(Mood,Weather,dot(ray,sunlight)),fog));
 if(Thermal>0.001){
  float ruin_crack=Ruin*(.65+.35*smoothstep(.12,.45,abs(pattern.g)));
  result=apply_thermal(result,eye,dist,N,ruin_crack,0.,0.);
 }
 gl_FragColor=vec4(result,1.);
}
