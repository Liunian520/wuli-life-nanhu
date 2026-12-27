#version 100
precision highp float;
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
uniform mat4 Model;
uniform mat4 Projection;
uniform vec4 View;
uniform vec2 DepthRow;
uniform vec3 DamageA;
uniform vec3 DamageB;
uniform vec4 CampusDmg[8];
varying vec3 P;
varying vec4 C;
varying vec3 ST;
varying vec3 N;
varying vec2 lightUv;
varying vec3 clip;
varying float Ruin;
void main(){
 P=position;
 Ruin=0.0;
 float totalDmg=DamageA.x+DamageA.y+DamageA.z+DamageB.x+DamageB.y+DamageB.z;
 if(P.y>0.85 && totalDmg>0.001){
  float ax=abs(P.x);
  float dmg=0.0;
  bool west=P.x<0.0;
  if(ax>=36.8 && ax<49.6 && P.z>=-253.5 && P.z<=-237.0){
   dmg=west?DamageA.x:DamageA.y;
  }else if(ax>=49.6 && ax<=76.0 && P.z>=-293.0 && P.z<=-239.5){
   dmg=west?DamageA.z:DamageB.x;
  }else if((ax>=7.0 && ax<49.6 && P.z>=-305.0 && P.z<-253.5) ||
           (ax>=7.0 && ax<36.8 && P.z>=-253.5 && P.z<=-243.5 && length(P.xz-vec2(0.0,-244.0))>35.5)){
   dmg=west?DamageB.y:DamageB.z;
  }
  if(dmg>0.001){
   vec3 cell=floor(P*0.20);
   float h1=fract(sin(dot(cell,vec3(12.9898,78.233,37.719)))*43758.5453);
   float h2=fract(sin(dot(cell,vec3(39.346,11.135,83.155)))*24634.6345);
   float h3=fract(sin(dot(cell,vec3(71.135,29.419,19.731)))*18731.2137);
   // Stage 1 (0..0.28): structural tremor and outward lean; Stage 2 (0.28..1): staggered free-fall collapse.
   float tremor=smoothstep(0.0,0.22,dmg)*(1.0-smoothstep(0.65,0.95,dmg));
   float leanPhase=smoothstep(0.05,0.48,dmg);
   float heightNorm=clamp((P.y-0.85)/24.0,0.0,1.2);
   // Upper stories detach slightly later and topple outward with gravitational acceleration.
   float delay=h1*0.24+(1.0-clamp(heightNorm,0.0,1.0))*0.10;
   float fall=clamp((dmg-delay)/0.72,0.0,1.0);
   float accel=fall*fall*(1.45-0.45*fall);
   vec2 outDir=normalize(vec2(west?-1.0:1.0,0.42)+(vec2(h1,h2)-0.5)*0.9);
   float shake=sin(dmg*72.0+h3*19.0)*0.32*tremor*heightNorm;
   float topple=leanPhase*heightNorm*4.2+accel*heightNorm*6.5;
   P.xz+=outDir*topple+vec2(h1-0.5,h2-0.5)*(3.8*accel+shake);
   float rubbleH=0.55+fract(h1*7.3)*2.9+0.075*P.y*(0.6+0.6*h3);
   P.y=mix(P.y,rubbleH,accel);
   Ruin=clamp(fall*1.25+leanPhase*0.25,0.0,1.0);
  }
 }
 // Whole-campus landmark damage zones (xy=world xz center, z=radius, w=collapse 0..1).
 float campusTotal=CampusDmg[0].w+CampusDmg[1].w+CampusDmg[2].w+CampusDmg[3].w
                  +CampusDmg[4].w+CampusDmg[5].w+CampusDmg[6].w+CampusDmg[7].w;
 if(P.y>0.85 && campusTotal>0.001){
  float cdmg=0.0;
  vec2 cdir=vec2(1.0,0.0);
  for(int i=0;i<8;i++){
   vec4 z=CampusDmg[i];
   if(z.w>0.001){
    vec2 d=P.xz-z.xy;
    float dist=length(d);
    if(dist<z.z){
     float falloff=1.0-smoothstep(z.z*0.58,z.z,dist);
     float eff=z.w*falloff;
     if(eff>cdmg){
      cdmg=eff;
      cdir=dist>0.01?d/dist:vec2(1.0,0.0);
     }
    }
   }
  }
  if(cdmg>0.001){
   vec3 cell=floor(P*0.16);
   float h1=fract(sin(dot(cell,vec3(12.9898,78.233,37.719)))*43758.5453);
   float h2=fract(sin(dot(cell,vec3(39.346,11.135,83.155)))*24634.6345);
   float h3=fract(sin(dot(cell,vec3(71.135,29.419,19.731)))*18731.2137);
   float tremor=smoothstep(0.0,0.22,cdmg)*(1.0-smoothstep(0.65,0.96,cdmg));
   float leanPhase=smoothstep(0.04,0.50,cdmg);
   float heightNorm=clamp((P.y-0.85)/22.0,0.0,1.3);
   float delay=h1*0.22+(1.0-clamp(heightNorm,0.0,1.0))*0.10;
   float fall=clamp((cdmg-delay)/0.72,0.0,1.0);
   float accel=fall*fall*(1.45-0.45*fall);
   vec2 outDir=normalize(cdir+(vec2(h1,h2)-0.5)*0.75);
   float shake=sin(cdmg*69.0+h3*19.0)*0.34*tremor*heightNorm;
   float topple=leanPhase*heightNorm*3.8+accel*heightNorm*6.0;
   P.xz+=outDir*topple+vec2(h1-0.5,h2-0.5)*(3.4*accel+shake);
   float rubbleH=0.55+fract(h1*7.3)*2.8+0.08*P.y*(0.6+0.6*h3);
   P.y=mix(P.y,rubbleH,accel);
   Ruin=max(Ruin,clamp(fall*1.25+leanPhase*0.30,0.0,1.0));
  }
 }
 if(normal.w==4. && View.w>=0.){
    float waves=sin(dot(P.xz,vec2(.68,.8))+View.w*1.5)
               +.55*sin(dot(P.xz,vec2(-.46,1.22))-View.w*1.86);
    P.y+=.013*waves*smoothstep(.25,.75,color0.r/255.);
 }
 N=normal.xyz;
 C=color0/255.;
 ST=vec3(texcoord,normal.w);
 lightUv=(P.xz+P.y*vec2(1.08,-0.64))/1600.+0.5;
 if(View.w<0.) gl_Position=vec4(lightUv*2.-1.,0.99-P.y*0.018,1.);
 else {
    vec4 world=Model*vec4(P,1.);
    if(DepthRow.x>0.){
        // Subtract before rotating, especially for near geometry far from
        // the origin. w=0 omits the already-applied camera translation.
        gl_Position=Projection*vec4(world.xyz-View.xyz,0.);
        gl_Position.z=DepthRow.x*gl_Position.w+DepthRow.y;
    }else gl_Position=Projection*world;
    clip=gl_Position.xyw;
    // Leave room for depth rounding on clipped sky triangles in WebGL.
    if(normal.w==9.) gl_Position.z=gl_Position.w*.99999;
 }
}
