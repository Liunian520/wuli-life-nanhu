#version 100
precision highp float;
#include "light/look.glsl"
varying vec3 P;
varying vec3 N;
varying vec4 C;
varying vec3 ST;
varying float Ruin;
uniform sampler2D Leaves;
uniform float RearPass;
uniform float Mood;
uniform float Weather;
uniform vec4 Sun;
uniform vec4 View;
void main(){
 if(RearPass<.5 && (P.y<.026 || (ST.z>3.5 && ST.z<4.5))) discard;
 // Exclude pavement itself from the rain mirror.
 if(Weather>1. && RearPass<.5 && P.y<.17 && abs(N.y)>.85)discard;
 vec3 base=C.rgb;
 if(ST.z>5.5 && ST.z<6.5){
  vec4 leaf=texture2D(Leaves,ST.xy);
  if(ST.z>6.15){
   if(leaf.g<.43)discard;
   base=mix(base*vec3(.68,.36,.38),base*1.14,leaf.b);
  }else{
   if(leaf.a<.46)discard;
   base*=.43+leaf.r*.86;
  }
 }
 vec3 n=dot(N,P-View.xyz)>0.?-N:N;
 float direct=max(dot(n,normalize(Sun.xyz)),0.);
 vec3 fill=Mood<.5?vec3(.55,.59,.70):(Mood<1.5?vec3(.61,.68,.77):vec3(.66,.65,.74));
 vec3 key=Mood<.5?vec3(.72,.49,.29):(Mood<1.5?vec3(.56,.50,.40):vec3(.53,.39,.32));
 if(Mood>2.5){fill=vec3(.62,.71,.81);key=vec3(.56,.55,.51);}
 if(Weather>0.){
    float rain=max(Weather-1.,0.);
    fill=mix(fill,mix(vec3(.76,.80,.855),vec3(.565,.66,.74),rain),min(Weather,1.));
    key*=mix(1.,mix(.42,.24,rain),min(Weather,1.));
 }
 // Keep the mirror in scene colour. The receiving surface performs
 // the display conversion once, after Fresnel and water distortion.
 gl_FragColor=vec4(base*(Look.skyFill*fill+Look.key*key*direct),1.);
}
