// Shared by the campus, sky, scenery and opaque combat materials. Compile-time
// constants keep WebGL 1 uniform slots free. Numbers in the constructor follow
// declaration order. Light energy is relative to the original vertex palette.
struct CampusLook {
    float key;
    float skyFill;
    float groundFill;
    float rim;
    float contact;
    float bias;
    float normalBias;
    float softRange;
    float exposure;
    float saturation;
    float splitTone;
    float bloomThreshold;
    float bloomKnee;
    float bloomGain;
    vec3 fogDensity;
    vec3 mineralRoughness;
    vec2 finishRoughness;
    float metalCoverage;
};
const CampusLook Look = CampusLook(
    1.065, .985, .94, .115, .26,  // sun, sky, ground return, rim, near occlusion
    .018, .068, 48.,             // height bias, projected normal bias, PCF range (m)
    1., 1.035, .032,             // exposure multiplier, chroma, split tone
    1.03, .36, .32,              // emitter threshold, soft knee, bloom energy
    vec3(.00073,.00155,.0041),   // clear, overcast, rain optical depth per metre
    vec3(.92,.83,.71),           // asphalt, split stone, paving roughness
    vec2(.295,.405), .97         // brushed metal, enamel roughness, bare metal coverage
);

float luminance709(vec3 c) { return dot(c,vec3(.2126,.7152,.0722)); }

// The albedo and legacy light factors were authored for direct display.
// Approximate gamma 2 with a lifted toe, then apply the ACES filmic fit in
// linear light. Preserve chroma around the knee and gently desaturate peaks.
vec3 displayColor(vec3 color) {
    vec3 c=max(color,vec3(0.));
    vec3 headroom=max(c-.53,vec3(0.));
    vec3 x=Look.exposure*(c*(.62*c+.065)+.46*headroom*headroom);
    vec3 y=sqrt((x*(2.51*x+.03))/(x*(2.43*x+.59)+.14));
    float l=luminance709(y);
    // Split tone fades at black and white so signage and white clouds stay clean.
    vec3 tone=mix(vec3(-.64,.03,.88),vec3(.85,.06,-.55),smoothstep(.18,.78,l));
    return clamp(mix(vec3(l),y,Look.saturation)+Look.splitTone*l*(1.-l)*tone,0.,1.);
}

// The sky panorama is already colour-graded. Restore warm dusk chroma
// lost to per-channel compression while retaining headroom in the sun.
vec3 displaySky(vec3 c,float hour,float weather) {
    float dusk=1.-step(.5,hour);
    float clear=1.-min(1.,weather);
    vec3 converted=displayColor(c*(1.+clear*(.055+.11*dusk)));
    vec3 chroma=c-luminance709(c);
    vec3 mapped=converted-luminance709(converted);
    return clamp(converted+clear*(.34+.38*dusk)*(chroma-mapped),0.,1.);
}

// Source-space bloom uses the emitter's own footprint. Ordinary surfaces,
// sky clouds, scope graphics and HUD never participate in the bright pass.
float bloomWeight(vec3 emission) {
    float energy=luminance709(emission)*Look.exposure;
    return Look.bloomGain*smoothstep(Look.bloomThreshold,Look.bloomThreshold+Look.bloomKnee,energy);
}
float lampPower(float hour) {
    return hour<.5 ? 1.92 : (hour<1.5 ? .84 : (hour<2.5 ? 1.39 : .67));
}
float solarHalo(float alignment,float transmission,vec3 tint) {
    // Keep atmospheric scattering separate from the small bright disc.
    float a=clamp(alignment,0.,1.);
    float bloom=bloomWeight(2.6*tint*transmission);
    return transmission*(.145*pow(a,9.)+bloom*1.34*pow(a,114.)+1.82*pow(a,3200.));
}

// One extinction model for meshes, alpha-tested leaves and translucent cards.
// Thin out low haze above the canopy and retain visibility on the aerial map.
float airFog(float dist,float eyeY,float surfaceY,float weather) {
    float range=dist*mix(1.,.27,smoothstep(18.,200.,eyeY));
    float density=mix(Look.fogDensity.x,Look.fogDensity.y,min(weather,1.));
    density=mix(density,Look.fogDensity.z,max(weather-1.,0.));
    float thickness=1.-.36*smoothstep(4.,54.,.5*(max(eyeY,0.)+max(surfaceY,0.)));
    float depth=range*(density+range*mix(.00000265,.000004,min(weather,1.)));
    return 1.-exp(-depth*thickness);
}
vec3 airColor(float hour,float weather,float sunCos) {
    vec3 haze=hour<.5 ? vec3(.91,.78,.75) : (hour<1.5 ? vec3(.78,.87,.95)
                : (hour<2.5 ? vec3(.985,.863,.795) : vec3(.77,.885,.968)));
    vec3 light=hour<.5 ? vec3(1.,.765,.521) : (hour<1.5 ? vec3(1.,.954,.87)
                : (hour<2.5 ? vec3(1.,.842,.79) : vec3(1.,.988,.95)));
    if(weather>0.){
        vec3 clouds=mix(vec3(.84,.876,.9),vec3(.65,.73,.775),max(weather-1.,0.));
        if(hour<.5 || (hour>1.5 && hour<2.5)) clouds+=vec3(.07,.018,-.024);
        haze=mix(haze,clouds,min(weather,1.));
    }
    float a=max(sunCos,0.);
    return mix(haze,light,mix(.24,.075,min(weather,1.))*a*a*a*a*a);
}
