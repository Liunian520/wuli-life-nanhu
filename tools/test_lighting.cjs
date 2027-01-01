// Exercise the actual shared GLSL on a WebGL 1 implementation. No game data,
// servers or player profiles required. Run with the Playwright tools installed.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const {chromium} = require('playwright');
const read = name => fs.readFileSync(path.join(__dirname, '..', 'src', name), 'utf8');
const look = read('light/look.glsl');
const inject = source => source.replace('#include "light/look.glsl"', look);
const raw = (file, key) => {
    const m = read(file).match(new RegExp('const ' + key + ': &str = r#"([\\s\\S]*?)"#;'));
    assert(m, key);
    return m[1];
};
const campus = read('campus.vert');
const scenery = name => raw('scenery.rs', name);
const vfx = name => raw('invasion/vfx.rs', name);
const contact = Array.from(read('light/contact.rs').matchAll(/(?:vertex|fragment): r#"([\s\S]*?)"#/g), m=>m[1]);
assert.equal(contact.length, 2);
const skin = read('invasion/vfx.rs').split('const FROG_SKIN_FRAG: &str = concat!(')[1].split('\n);')[0];
const frog = Array.from(skin.matchAll(/r#"([\s\S]*?)"#|include_str!\("([^"]+)"\)/g),
                        m => m[1] ?? read('invasion/'+m[2])).join('');
const passes = [
    contact,
    [vfx('FROG_VERT'), frog],
    [campus, read('campus.frag')],
    [campus, read('reflection.frag')],
    [scenery('SKY_VERT'), scenery('SKY_FRAG')],
    [scenery('SCENERY_VERT'), scenery('CUTOUT_FRAG')],
    [scenery('SCENERY_VERT'), scenery('BLEND_FRAG')],
    [vfx('ADDITIVE_VERT'), vfx('ADDITIVE_FRAG')],
    [vfx('FROG_VERT'), vfx('LIT_TEX_FRAG')],
].map(([vert,frag]) => [vert,inject(frag)]);

async function check() {
    const browser = await chromium.launch({channel: process.env.RENDER_BROWSER || 'msedge'});
    try {
        const page = await browser.newPage();
        const pixels = await page.evaluate(({passes, look}) => {
            const canvas = document.createElement('canvas');
            canvas.width = 256;
            canvas.height = 4;
            const gl = canvas.getContext('webgl', {antialias:false});
            if (!gl) throw Error('WebGL 1 unavailable');
            gl.getExtension('OES_standard_derivatives');
            function link(vs, fs) {
                const p = gl.createProgram();
                for (const [type, src] of [[gl.VERTEX_SHADER,vs],[gl.FRAGMENT_SHADER,fs]]) {
                    const shader = gl.createShader(type);
                    gl.shaderSource(shader,src);
                    gl.compileShader(shader);
                    if (!gl.getShaderParameter(shader,gl.COMPILE_STATUS)) throw Error(gl.getShaderInfoLog(shader));
                    gl.attachShader(p,shader);
                    gl.deleteShader(shader);
                }
                gl.linkProgram(p);
                if (!gl.getProgramParameter(p,gl.LINK_STATUS)) throw Error(gl.getProgramInfoLog(p));
                return p;
            }
            for (const pass of passes) gl.deleteProgram(link(...pass));
            const test = link('attribute vec2 pos; void main(){gl_Position=vec4(pos,0.,1.);}',
                'precision highp float;\n'+look+String.raw`
void main(){
    float v=(gl_FragCoord.x-.5)/128.;
    vec3 c=displayColor(vec3(v));
    if(gl_FragCoord.y>1.)c=vec3(bloomWeight(vec3(v)));
    if(gl_FragCoord.y>2.)c=vec3(airFog(v*160.,1.,0.,0.),airFog(v*160.,1.,0.,1.),airFog(v*160.,1.,0.,2.));
    if(gl_FragCoord.y>3.)c=vec3(airFog(v*160.,1.,90.,0.),airFog(v*160.,1.,0.,0.),airFog(v*160.,1.,0.,2.));
    gl_FragColor=vec4(c,1.);
}`);
            gl.useProgram(test);
            gl.disable(gl.DITHER);
            const pos = gl.getAttribLocation(test,'pos');
            gl.bindBuffer(gl.ARRAY_BUFFER,gl.createBuffer());
            gl.bufferData(gl.ARRAY_BUFFER,new Float32Array([-1,-1,3,-1,-1,3]),gl.STATIC_DRAW);
            gl.enableVertexAttribArray(pos);
            gl.vertexAttribPointer(pos,2,gl.FLOAT,false,0,0);
            gl.drawArrays(gl.TRIANGLES,0,3);
            const dst = new Uint8Array(256*4*4);
            gl.readPixels(0,0,256,4,gl.RGBA,gl.UNSIGNED_BYTE,dst);
            if (gl.getError() !== gl.NO_ERROR) throw Error('WebGL readback failed');
            // A small isolated copy of the actual PCF code with a constant
            // packed roof height and known AO. Test both sun and rain paths.
            const material = passes.find(pair => pair[1].includes('vec2 shadowLight('))[1];
            const filter = material.slice(material.indexOf('vec2 visibility('),material.indexOf('vec3 sky('));
            const shadow = link('attribute vec2 pos; void main(){gl_Position=vec4(pos,0.,1.);}',
                'precision highp float;\n'+look+'\nuniform sampler2D Shadow;\n'+
                'vec3 P;vec3 N;vec4 Sun;float Weather;vec2 lightUv;\n'+filter+
                'void main(){N=vec3(0.,1.,0.);Sun=vec4(.1,1.,.8,1.);Weather=gl_FragCoord.y>2.?2.:0.;'+
                'lightUv=gl_FragCoord.xy/256.;P=vec3(0.,mod(floor(gl_FragCoord.y),2.)*100.*5./255.,0.);'+
                'gl_FragColor=vec4(shadowLight(gl_FragCoord.x*.5),0.,1.);}');
            gl.useProgram(shadow);
            const attr = gl.getAttribLocation(shadow,'pos');
            gl.enableVertexAttribArray(attr);
            gl.vertexAttribPointer(attr,2,gl.FLOAT,false,0,0);
            gl.bindTexture(gl.TEXTURE_2D,gl.createTexture());
            gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);
            gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);
            gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA,1,1,0,gl.RGBA,gl.UNSIGNED_BYTE,new Uint8Array([5,0,86,255]));
            gl.drawArrays(gl.TRIANGLES,0,3);
            const check = new Uint8Array(dst.length);
            gl.readPixels(0,0,256,4,gl.RGBA,gl.UNSIGNED_BYTE,check);
            for(let i=0;i<check.length;i+=4){
                const open = Math.floor(i/1024)%2;
                if(check[i]!==255*open || Math.abs(check[i+1]-86)>1) throw Error('PCF or rain mask changed at '+i);
            }
            // Run the complete fragment shader on a flat test tile. Replacing
            // procedural albedo after applying AO would erase the blue channel.
            const ground = link('precision highp float; attribute vec2 pos; uniform float kind;'+
                'varying vec3 P,ST,N,clip;varying vec4 C;varying vec2 lightUv;varying float Ruin;'+
                'void main(){P=vec3(pos.x*4.,0.,pos.y*.1);ST=vec3(0.,0.,kind);N=vec3(0.,1.,0.);'+
                'clip=vec3(pos,1.);C=vec4(.5);lightUv=P.xz/1600.+.5;Ruin=0.;gl_Position=vec4(pos,0.,1.);}',material);
            gl.useProgram(ground);
            const xy=gl.getAttribLocation(ground,'pos');
            gl.enableVertexAttribArray(xy);
            gl.vertexAttribPointer(xy,2,gl.FLOAT,false,0,0);
            const uniform = name=>gl.getUniformLocation(ground,name);
            gl.uniform4f(uniform('View'),0,2,2,0);
            gl.uniform4f(uniform('Sun'),.02,1,.26,1);
            gl.uniform1f(uniform('Mood'),3);
            gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA,1,1,0,gl.RGBA,gl.UNSIGNED_BYTE,new Uint8Array([128,128,128,128]));
            gl.activeTexture(gl.TEXTURE1);
            gl.bindTexture(gl.TEXTURE_2D,gl.createTexture());
            gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);
            gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);
            gl.uniform1i(uniform('Shadow'),1);
            const patch = ao=>{
                gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA,1,1,0,gl.RGBA,gl.UNSIGNED_BYTE,new Uint8Array([0,0,ao,255]));
                gl.drawArrays(gl.TRIANGLES,0,3);
                gl.readPixels(0,0,256,4,gl.RGBA,gl.UNSIGNED_BYTE,check);
                return check.reduce((sum,b,i)=>sum+(i%4===1?b:0),0)/1024;
            };
            for (const kind of [1,2,3,24,25]) {
                gl.uniform1f(uniform('kind'),kind);
                const dry=patch(0),covered=patch(255);
                if (dry-covered<6 || covered<12) throw Error('Lost ground contact '+[kind,dry,covered]);
            }
            if (gl.getError() !== gl.NO_ERROR) throw Error('Ground shader readback failed');
            return Array.from(dst);
        },{passes,look});
        const pixel = (row, x, channel=0) => pixels[4*(256*row+x)+channel];
        for (let x=1;x<256;x++) {
            // The toe must not invert shadows, nor the shoulder blow out white stone.
            for(let c=0;c<3;c++) assert(pixel(0,x,c)>=pixel(0,x-1,c));
            assert(pixel(1,x)>=pixel(1,x-1));
            assert(pixel(2,x)<=pixel(2,x,1) && pixel(2,x,1)<=pixel(2,x,2));
            assert(pixel(3,x)<=pixel(3,x,1));
        }
        assert.equal(pixel(0,0),0);
        assert(pixel(0,16)>8 && pixel(0,64)>110 && pixel(0,64)<152);
        assert(pixel(0,128)<pixel(0,192) && pixel(0,192)<pixel(0,255));
        assert.equal(pixel(1,128),0);
        assert(pixel(1,192)>0 && pixel(1,192)<128);
        assert(pixel(2,128)<pixel(2,128,2) && pixel(3,128)<pixel(3,128,1));
        console.log('PASS WebGL 1, %d linked passes, exposure, bloom, height fog, PCF, AO and rain mask',passes.length);
    } finally { await browser.close(); }
}
check().catch(e => { console.error(e);process.exitCode=1; });
