#version 100
precision highp float;
varying vec3 P;
varying vec3 N;
varying vec4 C;
varying vec3 ST;
varying float Ruin;
uniform sampler2D Leaves;
uniform float RearPass;
uniform float Mood;
void main(){
 if(RearPass<.5 && (P.y<.026 || (ST.z>3.5 && ST.z<4.5))) discard;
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
 float direct=dot(N,normalize(vec3(-1.08,1.,.64)));
 vec3 tint=Mood<0.5?vec3(1.06,.92,.84):(Mood<1.5?vec3(1.,1.,1.):vec3(1.04,.96,1.));
 gl_FragColor=vec4(base*tint*(.78+.22*direct),1.);
}
