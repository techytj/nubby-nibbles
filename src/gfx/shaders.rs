//! The shaders behind the 3D look. All plain GLSL ES 1.00, so one source runs on
//! Windows, Linux, Mac and the Shield. `header` puts the quality switches in front.

/// Shared by every scene shader. The per-frame values travel as one array and the
/// lights as another, which keeps the cost of each draw call down.
pub const COMMON: &str = r#"
uniform highp vec4 uS[14];
uniform highp vec4 uL[16];
uniform highp vec4 uM[4];
#define CAM uS[0].xyz
#define TIME uS[0].w
#define KEY uS[1].xyz
#define KEYI uS[1].w
#define KEYC uS[2].rgb
#define EXPO uS[2].w
#define TOPC uS[3].rgb
#define STYLE uS[3].w
#define HORC uS[4].rgb
#define FOG uS[4].w
#define GNDC uS[5].rgb
#define NLIGHT uS[5].w
#define NEON uS[6].rgb
#define FLASH uS[6].w
#define FILL uS[7].rgb
#define PANIC uS[7].w
#define ACC uS[8].rgb
#define DIRECT uS[8].w
#define RES uS[9].xy
#define CLIPX uS[9].zw
#define SHADOWS uS[10].x
#define MIRROR uS[10].y
#define FADE uS[10].z
#define PULSE uS[10].w
"#;

pub const LIGHTING: &str = r#"
vec3 aces(vec3 x){ return clamp((x*(2.51*x+0.03))/(x*(2.43*x+0.59)+0.14),0.0,1.0); }

// the studio around everything: sky, horizon and ground, with soft light panels that
// give glossy things their highlights
vec3 envmap(vec3 d, float rough){
  float t=d.y*0.5+0.5;
  float s=0.16+rough*0.4;
  vec3 c=mix(GNDC,HORC,smoothstep(0.5-s,0.5+s*0.3,t));
  c=mix(c,TOPC,smoothstep(0.5,0.5+s*2.2,t));
  float e=mix(0.035,0.5,rough);
  float g=mix(1.0,0.22,rough);
  // a long panel overhead, and a smaller one behind the camera
  vec2 a=abs(vec2(d.x+0.22*d.z-0.12,d.z+0.42))-vec2(0.46,0.13);
  float p=(1.0-smoothstep(-e,e,a.x))*(1.0-smoothstep(-e,e,a.y))*step(0.0,d.y);
  vec2 b=abs(vec2(d.x-0.62,d.y-0.42))-vec2(0.10,0.26);
  float q=(1.0-smoothstep(-e,e,b.x))*(1.0-smoothstep(-e,e,b.y))*step(0.0,d.z);
  c+=KEYC*(p*3.4+q*1.6)*g;
  // the neon horizon
  float h=1.0-smoothstep(0.0,0.10+rough*0.5,abs(d.y+0.04));
  c+=NEON*h*0.55*g;
  return c;
}

float ggx(float nh,float r){ nh=min(nh,1.0); float a=max(r*r,0.004); a=a*a; float d=nh*nh*(a-1.0)+1.0; return min(a/(3.1416*d*d+1e-5),60.0); }
"#;

pub const MAP: &str = r#"
uniform sampler2D tMap;
uniform sampler2D tNoise;
vec3 mapAt(vec2 p){ return texture2D(tMap,(p+2.0)/vec2(32.0,35.0)).rgb; }
// how much of a light reaches a floor point past the walls: step towards it, keeping
// the tightest squeeze between the ray and a wall (gives soft-edged shadows)
float reach(vec2 p, vec2 l, float k){
  vec2 d=l-p; float len=length(d); if(len<0.01) return 1.0; d/=len;
  float t=0.10, s=1.0;
#if SHADOW_STEPS > 0
  for(int i=0;i<SHADOW_STEPS;i++){
    float h=mapAt(p+d*t).r*2.0;
    s=min(s,k*h/t+0.02);
    t+=clamp(h*0.9,0.09,1.4);
    if(t>len-0.1||s<0.03) break;
  }
#endif
  return clamp(s,0.0,1.0);
}
"#;

pub const OBJ_VS: &str = r#"
attribute vec3 a_pos; attribute vec3 a_nrm; attribute vec2 a_uv; attribute vec4 a_col;
uniform mat4 uVP; uniform mat4 uW;
varying highp vec3 vP; varying mediump vec3 vN; varying mediump vec4 vC; varying mediump vec2 vU; varying mediump vec3 vO;
void main(){
  vec3 p=a_pos, n=a_nrm;
  float kind=uM[2].x;
  if(kind>0.5&&kind<1.5){
    // a hinged mouth: every point turns about the jaw axis, most at the lips and not at
    // all at the back of the head; the lower jaw drops further than the upper lifts
    float a=a_uv.x; float s=a<0.0?-1.0:1.0; float w=1.0-abs(a)/3.14159;
    float open=uM[2].y*(s<0.0?1.25:0.75);
    float r=s*open*w; float c=cos(r), q=sin(r);
    p.xy=vec2(p.x*c-p.y*q,p.x*q+p.y*c);
    n.xy=vec2(n.x*c-n.y*q,n.x*q+n.y*c);
  }else if(kind>1.5&&kind<2.5){
    // cloth: waves grow towards the loose end
    float t=a_uv.x; float ph=uM[2].z;
    p.z+=sin(TIME*uM[2].w+ph-t*4.6)*t*uM[2].y;
    p.y+=sin(TIME*uM[2].w*0.73+ph*1.7-t*3.4)*t*uM[2].y*0.55-t*t*0.10;
    n=normalize(n+vec3(cos(TIME*uM[2].w+ph-t*4.6)*0.55*t,0.0,0.0));
  }else if(kind>2.5&&kind<3.5){
    // a swaying hem
    float t=clamp(-p.y*1.1,0.0,1.0);
    p.x+=sin(TIME*7.0+uM[2].z+p.z*2.6)*0.07*t*uM[2].y;
    p.z+=cos(TIME*6.1+uM[2].z+p.x*2.6)*0.07*t*uM[2].y;
  }
  vec4 w=uW*vec4(p,1.0);
  vP=w.xyz; vN=mat3(uW[0].xyz,uW[1].xyz,uW[2].xyz)*n; vC=a_col; vU=a_uv; vO=p;
  gl_Position=uVP*w;
}
"#;

/// uM[0] tint rgb, alpha; uM[1] glow rgb, glow strength on tinted parts;
/// uM[2] shape (kind and numbers); uM[3] roughness, metal, rim light, style
pub const OBJ_FS: &str = r#"
varying highp vec3 vP; varying mediump vec3 vN; varying mediump vec4 vC; varying mediump vec2 vU; varying mediump vec3 vO;
void main(){
  if(vP.x<CLIPX.x||vP.x>CLIPX.y) discard;
  if(MIRROR>0.5&&vP.y<0.0) discard;
  vec3 V=normalize(CAM-vP), N=normalize(vN);
  if(!gl_FrontFacing&&uM[3].w<0.5) N=dot(N,V)<0.0?-N:N;
  vec3 base=mix(vC.rgb,vC.rgb*uM[0].rgb,vU.y);
  float style=uM[3].w;
  float rough=clamp(uM[3].x*vC.a,0.04,1.0), metal=uM[3].y;
  float nv=max(dot(N,V),0.0);
  float fr=pow(max(1.0-nv,0.0),5.0);
  if(style>1.5&&style<2.5){
    // a glass bubble: clear face on, bright at its edge, with a slow sheen
    float e=pow(max(1.0-nv,0.0),2.2);
    float band=sin(vO.y*9.0-TIME*3.0+sin(vO.x*4.0+TIME))*0.5+0.5;
    vec3 c=uM[1].rgb*(e*2.6+band*e*0.9+0.05)+envmap(reflect(-V,N),0.05)*(0.10+e*0.5);
    float a=clamp(0.06+e*0.55,0.0,1.0)*uM[0].a;
    if(DIRECT>0.5) c=aces(c*EXPO);
    gl_FragColor=vec4(c*uM[0].a,a); return;
  }
  if(style>5.5){
    // a neon sign: dark gloss faces with a lit tube let into the edge
    float h=vC.r; float e=abs(h-1.55); float flat_=smoothstep(1.92,1.999,h);
    float core=1.0-smoothstep(0.26,0.36,e);
    float run=pow(0.5+0.5*sin(vP.x*0.9-TIME*2.0),12.0);
    vec3 fc=uM[0].rgb*mix(0.30,1.0,flat_)*(0.35+0.65*smoothstep(-0.6,0.6,vO.z));
    vec3 c3=fc*(0.45+KEYC*max(dot(N,KEY),0.0)*0.9)+envmap(reflect(-V,N),0.12)*(0.10+0.5*fr);
    c3+=uM[1].rgb*(core*2.6+exp(-max(vC.g-0.045,0.0)*16.0)*flat_*0.35+(1.0-smoothstep(0.0,1.0,h))*0.35)*(1.0+run*1.2);
    c3+=core*0.8;
    if(DIRECT>0.5) c3=aces(c3*EXPO);
    gl_FragColor=vec4(c3*uM[0].a,uM[0].a); return;
  }
  if(style>3.5){
    // the land below: windows on the towers, plain stone elsewhere
    vec3 b2=vC.rgb; vec3 g2=vec3(0.0); float up2=max(N.y,0.0);
    if(style>4.5){
      vec2 q=vec2((abs(N.x)>0.5?vP.z:vP.x)*2.6,vP.y*1.5); vec2 id=floor(q), f=abs(fract(q)-0.5);
      float seed=dot(vC.rgb,vec3(17.0,59.0,113.0));
      float r1=fract(sin(dot(id,vec2(12.9898,78.233))+floor(seed*50.0))*43758.5453);
      float win=step(f.x,0.30)*step(f.y,0.28)*step(abs(N.y),0.5);
      vec3 warm=mix(vec3(1.0,0.55,0.22),vec3(0.35,0.72,1.0),step(0.62,vC.g));
      g2=warm*win*step(0.58,r1)*(0.35+0.9*fract(r1*7.3));
      // a lit sign on some, a beacon on the tallest
      float band=step(0.80,vC.b)*step(abs(N.y),0.5)*smoothstep(0.35,0.0,abs(fract(vP.y*0.09+vC.r)-0.5)*10.0);
      g2+=mix(NEON,ACC,step(0.9,vC.b))*band*1.5;
      b2=vec3(0.018,0.018,0.040)*(0.7+0.8*vC.r);
    }
    float nl2=max(dot(N,KEY),0.0);
    vec3 c2=b2*(mix(GNDC,TOPC,N.y*0.5+0.5)*2.2+KEYC*KEYI*nl2*0.9+0.02);
    c2+=mix(HORC,ACC,0.25)*pow(max(1.0-nv,0.0),3.0)*0.35*b2*8.0+g2+uM[1].rgb*smoothstep(uM[2].y,uM[2].z,vP.y);
    float haze=1.0-exp((vP.y+4.0)*uM[2].w);
    c2=mix(c2,HORC*1.25,clamp(haze,0.0,0.93));
    float far2=length(vP.xz-vec2(14.0,14.0)); c2=mix(c2,HORC,smoothstep(34.0,72.0,far2));
    gl_FragColor=vec4(c2,1.0); return;
  }
  vec3 f0=mix(vec3(0.045),base,metal);
  vec3 F=f0+(max(vec3(1.0-rough),f0)-f0)*fr;
  vec3 dif=base*(1.0-metal);
  float up=N.y*0.5+0.5;
  float ao=mix(0.45,1.0,smoothstep(-0.9,0.35,vO.y+N.y*0.35));
  vec3 amb=mix(GNDC,mix(HORC,TOPC,0.5),up)*1.15+0.05;
  // (a roughness of 3 and up marks the dull inside of a mouth or a robe)
  float dull=smoothstep(2.0,3.2,vC.a); F*=1.0-dull;
  float nl=dot(N,KEY);
  float wrap=max((nl+0.35)/1.35,0.0);
  vec3 c=dif*(amb*ao+KEYC*KEYI*wrap*wrap);
  vec3 Hh=normalize(V+KEY);
  c+=KEYC*KEYI*ggx(max(dot(N,Hh),0.0),max(rough,0.12))*F*max(nl,0.0)*0.8;
  for(int i=0;i<LIGHTS;i++){
    if(float(i)>=NLIGHT) break;
    vec4 l=uL[i*2]; vec3 d=l.xyz-vP; float r2=dot(d,d); float dist=sqrt(r2)+1e-4;
    float at=max(1.0-dist/l.w,0.0); at=at*at/(1.0+r2*0.35);
    vec3 L=d/dist;
    vec3 lc=uL[i*2+1].rgb*at;
    float sel=1.0-uL[i*2+1].a*uM[2].x*0.0;
    c+=lc*sel*(dif*max(dot(N,L)*0.7+0.3,0.0)*1.5+F*pow(max(dot(reflect(-V,N),L),0.0),mix(60.0,6.0,rough))*1.4);
  }
  c+=envmap(reflect(-V,N),rough)*F*ao;
  // light catching the edges
  float rim=pow(max(1.0-nv,0.0),2.6)*uM[3].z*(1.0-dull);
  c+=mix(uM[0].rgb,vec3(1.0),0.35)*rim*(0.45+0.55*up);
  // light passing through soft bodies
  c+=dif*uM[1].rgb*uM[1].a*(0.35+0.65*pow(max(1.0-nv,0.0),1.5))*vU.y;
  if(style>0.5&&style<1.5) c=base*uM[1].a+uM[1].rgb*(0.55+0.45*nv);
  if(style>2.5&&style<3.5){
    // cut crystal
    float k=abs(sin(vO.x*7.0+vO.y*5.0)*cos(vO.z*6.0-vO.y*4.0));
    c+=uM[1].rgb*(0.25+k*0.8+fr*2.0);
  }
  float fog=clamp(FOG*max(-vP.y-0.5,0.0)*0.16,0.0,1.0);
  c=mix(c,HORC,fog);
  if(DIRECT>0.5) c=aces(c*EXPO);
  gl_FragColor=vec4(min(c,vec3(40.0))*uM[0].a,uM[0].a);
}
"#;

pub const WALL_VS: &str = r#"
attribute vec3 a_pos; attribute vec3 a_nrm; attribute vec2 a_uv; attribute vec4 a_col;
uniform mat4 uVP; uniform mat4 uW;
varying highp vec3 vP; varying mediump vec3 vN; varying mediump vec3 vC; varying highp float vA;
void main(){
  vec4 w=uW*vec4(a_pos,1.0);
  // the walls rise out of the floor as a level begins, in a wave from the pen
  float d=length(w.xz-vec2(14.0,14.5));
  float k=clamp(uM[0].x*2.4-d*0.075,0.0,1.0);
  k=1.0-pow(1.0-k,3.0);
  w.y=w.y*k-0.03*(1.0-k);
  vP=w.xyz; vN=a_nrm; vC=a_col.rgb; vA=a_uv.x;
  gl_Position=uVP*w;
}
"#;

/// STYLE: 0 neon city, 1 jade garden, 2 frost temple, 3 thunder peak, 4 ember dojo
pub const WALL_FS: &str = r#"
varying highp vec3 vP; varying mediump vec3 vN; varying mediump vec3 vC; varying highp float vA;
void main(){
  if(MIRROR>0.5&&vP.y<0.0) discard;
  vec3 V=normalize(CAM-vP), N=normalize(vN);
  float h=vC.r;            // 0 foot, 1..2 round the edge, 2 flat top
  float deep=vC.g;
  float flat_=smoothstep(1.92,1.999,h);
  vec4 n1=texture2D(tNoise,vP.xz*0.11+vP.y*0.07);
  vec4 n2=texture2D(tNoise,vP.xz*0.37+vP.y*0.21);
  vec3 base=FILL, glow=vec3(0.0);
  float rough=0.22, metal=0.0, coat=1.0;
  vec3 nn=vec3(n2.r-0.5,0.0,n2.a-0.5);
  if(STYLE<0.5){
    // smoked glass over a dim circuit
    vec2 g=abs(fract(vP.xz*2.0)-0.5);
    float line=smoothstep(0.47,0.5,max(g.x,g.y))*flat_;
    float cell=texture2D(tNoise,(floor(vP.xz*2.0)+0.5)*0.0371).b;
    float on=step(0.90,cell)*(0.5+0.5*sin(TIME*1.6+cell*90.0));
    glow+=NEON*(line*0.05+on*0.22*flat_);
    base*=0.55+0.5*n1.r; rough=0.10;
  }else if(STYLE<1.5){
    // carved jade, moss in the hollows
    float vein=smoothstep(0.10,0.0,abs(n1.r-n1.a));
    base=mix(FILL,FILL*1.9+0.04,n1.r); base+=vec3(0.10,0.16,0.11)*vein;
    float moss=smoothstep(0.46,0.62,n1.a+n2.r*0.25)*smoothstep(0.12,0.5,deep)*flat_;
    base=mix(base,vec3(0.055,0.15,0.03)*(0.55+n2.b*0.9),moss);
    rough=mix(0.16,0.95,moss); coat=1.0-moss*0.9; N=normalize(N+nn*moss*1.6);
  }else if(STYLE<2.5){
    // blue ice: cracks inside, frost on top
    float crack=1.0-smoothstep(0.0,0.10,texture2D(tNoise,vP.xz*0.10+V.xz*0.03).g);
    float frost=smoothstep(0.42,0.75,n2.r*0.6+n1.a*0.55);
    base=mix(FILL,vec3(0.50,0.66,0.80),frost*0.55*flat_)+crack*vec3(0.16,0.27,0.36);
    glow+=NEON*crack*0.10; rough=mix(0.06,0.6,frost*flat_); N=normalize(N+nn*0.18);
  }else if(STYLE<3.5){
    // storm-tower steel: brushed plates and rivets
    vec2 q=vP.xz*vec2(0.75,0.75); vec2 f=abs(fract(q)-0.5);
    float seam=smoothstep(0.475,0.5,max(f.x,f.y))*flat_;
    float riv=(1.0-smoothstep(0.045,0.06,length(f-0.40)))*flat_;
    float brush=texture2D(tNoise,vP.xz*vec2(0.05,1.7)).b;
    base=FILL*(0.75+0.35*brush+0.25*n1.r)*(1.0-seam*0.75)+riv*0.12; metal=0.85; rough=0.30+brush*0.14;
    glow+=NEON*seam*0.05*(0.4+PULSE);
  }else{
    // black volcanic glass with embers in the cracks
    float cr=texture2D(tNoise,vP.xz*0.085).g;
    float hot=(1.0-smoothstep(0.0,0.11,cr))*(0.55+0.45*sin(TIME*1.3+n1.r*14.0));
    base=FILL*(0.35+0.6*n1.r); rough=0.13+0.3*n2.r; N=normalize(N+nn*0.30);
    glow+=vec3(1.0,0.26,0.04)*hot*(0.75*flat_+0.25);
  }
  float nv=max(dot(N,V),0.0);
  float fr=pow(max(1.0-nv,0.0),5.0);
  vec3 F=mix(vec3(0.05),base,metal); F+=(vec3(1.0-rough)-F)*max(fr,0.0);
  vec3 dif=base*(1.0-metal*0.75);
  float side=1.0-smoothstep(0.0,1.0,h);
  float ao=mix(1.0,0.35,side);
  vec3 c=dif*(mix(GNDC,TOPC,N.y*0.5+0.5)*1.1+0.03)*ao;
  float nl=max(dot(N,KEY),0.0);
  c+=dif*KEYC*KEYI*nl*ao;
  c+=KEYC*KEYI*ggx(max(dot(N,normalize(V+KEY)),0.0),max(rough,0.14))*F*nl*0.6;
  for(int i=0;i<LIGHTS;i++){
    if(float(i)>=NLIGHT) break;
    vec4 l=uL[i*2]; vec3 d=l.xyz-vP; float r2=dot(d,d); float dist=sqrt(r2)+1e-4;
    float at=max(1.0-dist/l.w,0.0); at=at*at/(1.0+r2*0.30);
    vec3 L=d/dist;
    c+=uL[i*2+1].rgb*at*((dif*1.6+0.02)*max(dot(N,L),0.0)+F*pow(max(dot(reflect(-V,N),L),0.0),mix(50.0,7.0,rough))*1.5);
  }
  c+=envmap(reflect(-V,N),rough)*F*mix(0.75,0.42,flat_)*coat*ao;
  c+=glow;
  // the neon tube let into the rounded edge, with light running along it
  float e=abs(h-1.60);
  float core=1.0-smoothstep(0.20,0.30,e);
  // (an edge turned away from the viewer shows only a sliver of it, thinner than a pixel on
  // small pictures: there the light reaches right up to the top)
  core=max(core,step(1.6,h)*smoothstep(0.02,0.09,V.y-dot(normalize(vN),V)));
  float halo=exp(-max(e-0.2,0.0)*2.6)*(1.0-side)*(1.0-flat_);
  float inner=exp(-max(deep-0.17,0.0)*5.0)*flat_;
  float run=pow(0.5+0.5*sin(vA*0.42-TIME*2.2),10.0);
  vec3 neon=mix(NEON,vec3(1.0),clamp(FLASH,0.0,1.0));
  neon=mix(neon,vec3(0.16,0.34,1.0)*(1.0+0.35*sin(TIME*9.0)),PANIC*0.65*(1.0-FLASH));
  float power=(1.0+run*0.9+PULSE*0.5+FLASH*1.4);
  c+=neon*(core*2.3+halo*0.38+inner*0.24)*power;
  c+=core*vec3(0.42)*power*0.6;
  // and its light washing down the side
  c+=neon*side*0.0+neon*dif*side*2.2*smoothstep(-0.1,0.6,vP.y);
  c*=1.0+FLASH*0.2;
  if(DIRECT>0.5) c=aces(c*EXPO);
  gl_FragColor=vec4(c,1.0);
}
"#;

pub const FLOOR_VS: &str = r#"
attribute vec3 a_pos; attribute vec3 a_nrm; attribute vec2 a_uv; attribute vec4 a_col;
uniform mat4 uVP; uniform mat4 uW;
varying highp vec3 vP; varying mediump vec3 vN; varying mediump vec4 vC;
void main(){ vec4 w=uW*vec4(a_pos,1.0); vP=w.xyz; vN=a_nrm; vC=a_col; gl_Position=uVP*w; }
"#;

/// uM[1..3] hold the feet of the actors, for their contact shadows
pub const FLOOR_FS: &str = r#"
varying highp vec3 vP; varying mediump vec3 vN; varying mediump vec4 vC;
uniform sampler2D tRefl;
uniform highp vec4 uF[8];
void main(){
  vec3 V=normalize(CAM-vP), N=normalize(vN);
  vec3 m=mapAt(vP.xz);
  float d=m.r*2.0;                 // to the nearest wall
  float topf=step(0.5,vN.y);
  vec4 n1=texture2D(tNoise,vP.xz*0.09);
  vec4 n2=texture2D(tNoise,vP.xz*0.41);
  vec3 base; float rough=0.3, refl=0.5; vec2 warp=(vec2(n1.r,n1.a)-0.5)*0.004; vec3 glow=vec3(0.0);
  vec2 cell=fract(vP.xz)-0.5; vec2 ac=abs(cell);
  float seam=smoothstep(0.455,0.495,max(ac.x,ac.y));
  if(STYLE<0.5){
    base=vec3(0.020,0.021,0.040)*(0.8+0.7*n1.r); refl=0.85*(1.0-seam*0.7);
    rough=0.12+n1.a*0.18; glow=NEON*seam*0.018; base*=1.0-seam*0.5;
  }else if(STYLE<1.5){
    // still water over dark stone
    vec2 r=vec2(texture2D(tNoise,vP.xz*0.16+TIME*0.013).r,texture2D(tNoise,vP.xz*0.16-TIME*0.011).a)-0.5;
    warp=r*0.020; float st=smoothstep(0.02,0.16,n1.g);
    base=mix(vec3(0.010,0.022,0.018),vec3(0.028,0.052,0.040),st*n2.r*1.4); refl=0.95; rough=0.05;
    glow=vec3(0.30,0.75,0.55)*pow(clamp(1.0-abs(r.x+r.y)*9.0,0.0,1.0),6.0)*0.030;
  }else if(STYLE<2.5){
    float cr=1.0-smoothstep(0.0,0.07,n1.g);
    base=mix(vec3(0.012,0.030,0.058),vec3(0.055,0.100,0.150),smoothstep(0.45,0.8,n1.a*0.7+n2.r*0.4)*0.55)+cr*vec3(0.035,0.065,0.09);
    refl=0.80; rough=0.10+n2.r*0.16; warp*=0.8;
  }else if(STYLE<3.5){
    float br=texture2D(tNoise,vP.xz*vec2(1.6,0.05)).b;
    base=vec3(0.036,0.040,0.055)*(0.7+0.5*br+0.4*n1.r)*(1.0-seam*0.7);
    refl=0.62*(1.0-seam*0.6); rough=0.24; glow=NEON*seam*0.02*(1.0+PULSE*3.0);
    warp+=vec2(br-0.5)*0.006;
  }else{
    float cr=texture2D(tNoise,vP.xz*0.10+0.37).g;
    float hot=1.0-smoothstep(0.0,0.05,cr);
    base=vec3(0.026,0.018,0.018)*(0.5+n1.r); refl=0.62; rough=0.2+n2.r*0.2;
    glow=vec3(1.0,0.22,0.03)*hot*(0.16+0.12*sin(TIME*1.1+n1.a*16.0));
  }
  float ao=1.0-m.g*0.85; ao*=0.55+0.45*smoothstep(0.0,0.5,d);
  float nv=max(dot(N,V),0.0);
  vec3 neon=mix(NEON,vec3(1.0),clamp(FLASH,0.0,1.0));
  neon=mix(neon,vec3(0.16,0.34,1.0),PANIC*0.65*(1.0-FLASH));
  vec3 c=base*(mix(HORC,TOPC,0.5)*0.9+0.02)*ao;
  // the key light, blocked by the walls
  float sun=topf*reach(vP.xz,vP.xz+KEY.xz/max(KEY.y,0.2)*0.62,5.0);
  c+=base*KEYC*KEYI*max(KEY.y,0.0)*sun*ao*1.2;
  // the wall tubes lighting the floor
  c+=neon*(exp(-d*3.0)*0.40+exp(-d*1.1)*0.055)*(base*7.0+0.05)*topf*(1.0+PULSE*0.5+FLASH*1.5);
  vec3 R=reflect(-V,vec3(warp.x*2.0,1.0,warp.y*2.0));
  for(int i=0;i<LIGHTS;i++){
    if(float(i)>=NLIGHT) break;
    vec4 l=uL[i*2]; vec3 q=l.xyz-vP; float r2=dot(q,q); float dist=sqrt(r2)+1e-4;
    float at=max(1.0-dist/l.w,0.0); if(at<=0.0) continue;
    at=at*at/(1.0+r2*0.22);
    float sh=float(i)<SHADOWS?reach(vP.xz,l.xz,3.2):1.0;
    vec3 L=q/dist;
    c+=uL[i*2+1].rgb*at*sh*((base*3.2+0.016)*max(L.y,0.05)+pow(max(dot(R,L),0.0),mix(90.0,14.0,rough))*refl*0.55);
  }
  // contact shadows
  float sh=1.0;
  for(int i=0;i<8;i++){
    vec4 f=uF[i]; if(f.w<=0.0) break;
    vec2 q=(vP.xz-f.xy-vec2(-KEY.x,-KEY.z)*f.z*0.6)/f.w;
    sh*=1.0-0.78*exp(-dot(q,q)*1.7)/(1.0+f.z*1.6);
  }
  c*=mix(1.0,sh,topf);
  // the mirror image underneath
#if REFLECT
  vec2 uv=gl_FragCoord.xy/RES+warp;
  vec3 mir=texture2D(tRefl,uv).rgb;
#if REFLECT > 1
  vec2 bl=vec2(0.0018,0.0032)*(1.0+rough*7.0);
  mir=mir*0.4+(texture2D(tRefl,uv+bl).rgb+texture2D(tRefl,uv-bl).rgb+texture2D(tRefl,uv+vec2(bl.x,-bl.y)).rgb+texture2D(tRefl,uv-vec2(bl.x,-bl.y)).rgb)*0.15;
#endif
  float fr=0.16+0.84*pow(max(1.0-nv,0.0),4.0);
  c+=mir*fr*refl*topf*mix(0.7,1.0,sh)*1.5;
#endif
  c+=envmap(reflect(-V,N),rough)*0.05*refl*ao*topf;
  c+=glow*topf*sh;
  // the slab's edge: a dark rim with a strip of light round it
  float strip=smoothstep(0.07,0.0,abs(vP.y+0.42))*(1.0-topf);
  c+=neon*strip*3.0+neon*(1.0-topf)*exp(-abs(vP.y+0.42)*4.0)*0.22;
  c+=(1.0-topf)*vec3(0.012,0.013,0.022);
  float fog=clamp(FOG*max(-vP.y-0.6,0.0)*0.3,0.0,1.0);
  c=mix(c,HORC*0.5,fog*(1.0-topf));
  gl_FragColor=vec4(c,1.0);
}
"#;

pub const SKY_VS: &str = r#"
attribute vec3 a_pos; attribute vec3 a_nrm; attribute vec2 a_uv; attribute vec4 a_col;
uniform mat4 uVP; uniform mat4 uW;
varying highp vec3 vR; varying mediump vec2 vS;
void main(){ gl_Position=vec4(a_pos.xy,0.9999,1.0); vS=a_pos.xy;
  vec4 a=uW*vec4(a_pos.xy,-1.0,1.0), b=uW*vec4(a_pos.xy,1.0,1.0); vR=b.xyz/b.w-a.xyz/a.w; }
"#;

/// What lies far below and beyond the floating maze: a real plane far beneath, so it
/// slides against the maze as the camera moves.
pub const SKY_FS: &str = r#"
varying highp vec3 vR; varying mediump vec2 vS;
float nz(vec2 p){ return texture2D(tNoise,p).r; }
float n2z(vec2 p){ return texture2D(tNoise,p).a; }
void main(){
  highp vec3 d=normalize(vR);
  float depth=uM[0].x;
  float below=step(0.02,-d.y);
  float t=depth/max(-d.y,0.05);
  highp vec2 p=CAM.xz+d.xz*t;
  float far=exp(-max(t-depth,0.0)*0.035);
  vec3 sky=mix(HORC,TOPC,smoothstep(0.0,0.55,d.y));
  vec3 c=HORC;
  if(STYLE<0.5){
    // the city at night: blocks of roofs, lit streets, traffic
    vec2 g=p/7.5; vec2 id=floor(g); vec2 f=fract(g);
    float r=texture2D(tNoise,(id+0.5)*0.0137).b, r2=texture2D(tNoise,(id+7.5)*0.0137).b;
    float street=max(smoothstep(0.42,0.46,abs(f.x-0.5)),smoothstep(0.42,0.46,abs(f.y-0.5)));
    vec2 b=fract(f*3.0*(1.0+floor(r*2.0))); float gap=smoothstep(0.40,0.47,max(abs(b.x-0.5),abs(b.y-0.5)));
    vec3 roof=vec3(0.010,0.011,0.026)*(0.6+r*1.4)*(1.0-gap*0.6);
    vec2 w=fract(p*2.7)-0.5; float lit=step(0.93,texture2D(tNoise,(floor(p*2.7)+0.5)*0.0113).b);
    roof+=mix(vec3(1.0,0.62,0.28),vec3(0.30,0.75,1.0),step(0.5,r2))*lit*(1.0-smoothstep(0.1,0.32,max(abs(w.x),abs(w.y))))*0.55;
    vec3 sign=mix(vec3(1.0,0.12,0.55),vec3(0.10,0.75,1.0),step(0.5,r));
    roof+=sign*step(0.80,r2)*exp(-dot(f-0.5,f-0.5)*26.0)*(0.35+0.10*sin(TIME*2.0+r*40.0));
    vec3 st=vec3(0.018,0.014,0.030)+vec3(1.0,0.55,0.22)*0.035;
    float ax=step(abs(f.y-0.5),0.46); // which way this street runs
    float lane=ax>0.5?f.x:f.y; float along=ax>0.5?p.y:p.x; float side=lane>0.5?1.0:-1.0;
    float car=texture2D(tNoise,vec2(floor(along*0.55+TIME*2.6*side)*0.0173,(ax>0.5?id.x:id.y+9.0)*0.031+side*0.2)).b;
    float seg2=fract(along*0.55+TIME*2.6*side)-0.5; float ln=(abs(lane-0.5)-0.472)*7.5;
    st+=mix(vec3(1.0,0.09,0.05),vec3(1.0,0.82,0.55),step(0.0,side))*step(0.66,car)*exp(-ln*ln*70.0-seg2*seg2*26.0)*1.5;
    st+=vec3(1.0,0.55,0.22)*0.02;
    c=mix(roof,st,street);
    c+=vec3(0.16,0.05,0.24)*nz(p*0.011+TIME*0.002)*0.22;
  }else if(STYLE<1.5){
    // a misty lake with lily pads
    vec2 q=p*0.05; float a=nz(q+TIME*0.006),b=n2z(q*1.7-TIME*0.007);
    c=mix(vec3(0.004,0.026,0.026),vec3(0.012,0.075,0.062),a);
    c+=vec3(0.25,0.55,0.40)*pow(clamp(a*b*2.3,0.0,1.0),9.0)*0.35;
    vec2 g=p/3.1; vec2 id=floor(g); vec2 r=vec2(texture2D(tNoise,(id+0.5)*0.0171).b,texture2D(tNoise,(id+4.5)*0.0171).b);
    vec2 o=fract(g)-0.5-(r-0.5)*0.42+0.02*sin(TIME*0.5+r.x*30.0); float rad=0.15+r.y*0.20; float l=length(o);
    float an=atan(o.y,o.x); float cut=smoothstep(0.10,0.22,abs(mod(an+r.x*6.28,6.2832)-3.1416));
    float pad=(1.0-smoothstep(rad-0.012,rad,l))*step(0.55,r.x)*cut;
    c=mix(c,vec3(0.018,0.095,0.040)*(0.65+0.7*l/rad)+vec3(0.02,0.06,0.02)*smoothstep(rad*0.8,rad,l),pad);
    float bud=exp(-l*l*900.0)*step(0.86,r.x); c+=vec3(1.0,0.35,0.55)*bud*1.3;
    float mist=nz(p*0.012+vec2(TIME*0.006,0.0))*0.6+n2z(p*0.028-TIME*0.005)*0.4;
    c=mix(c,vec3(0.06,0.15,0.13),smoothstep(0.42,0.85,mist)*0.65);
  }else if(STYLE<2.5){
    // glacier and crevasses under a drifting aurora
    float cr=texture2D(tNoise,p*0.013).g; float s=nz(p*0.03),k=n2z(p*0.11);
    c=mix(vec3(0.010,0.042,0.085),vec3(0.10,0.19,0.27),smoothstep(0.03,0.22,cr)*(0.45+0.55*s));
    c*=0.72+0.5*k;
    c+=vec3(0.02,0.30,0.42)*(1.0-smoothstep(0.0,0.06,cr))*0.55;
    float au=nz(vec2(p.x*0.010+TIME*0.004,p.y*0.0025)); au=pow(clamp(1.0-abs(au-0.5)*7.0,0.0,1.0),2.0);
    c+=mix(vec3(0.05,0.55,0.34),vec3(0.30,0.16,0.62),n2z(p*0.006))*au*0.22;
  }else if(STYLE<3.5){
    // above the storm: rolling cloud tops, lit from inside by lightning
    vec2 q=p*0.013; float a=nz(q+TIME*0.0035),b=n2z(q*2.3+a*0.25-TIME*0.006); float cl=a*0.62+b*0.48;
    float lx=nz(q+vec2(0.012,0.016)+TIME*0.0035)*0.62+n2z((q+vec2(0.012,0.016))*2.3+a*0.25-TIME*0.006)*0.48;
    c=mix(vec3(0.010,0.012,0.032),vec3(0.105,0.115,0.185),smoothstep(0.30,0.85,cl));
    c+=vec3(0.30,0.30,0.46)*clamp(cl-lx,0.0,1.0)*2.4;
    float slot=floor(TIME*0.55); float rr=fract(sin(slot*91.7)*4375.5); float ph=fract(TIME*0.55);
    vec2 bp=vec2(fract(sin(slot*13.1)*731.3)-0.5,fract(sin(slot*47.9)*911.7)-0.5)*vec2(80.0,40.0)+vec2(14.0,10.0);
    float fl=step(0.45,rr)*exp(-ph*9.0)*(0.6+0.4*sin(ph*90.0));
    c+=vec3(0.55,0.60,1.0)*fl*exp(-length(p-bp)*0.045)*(0.25+cl*1.2);
  }else{
    // the lava lake: cooled plates drifting on fire
    vec2 q=p*0.022+vec2(TIME*0.0018,-TIME*0.0026); q+=(vec2(nz(p*0.02),n2z(p*0.02))-0.5)*0.05;
    float cr=texture2D(tNoise,q).g; float h=nz(p*0.05-TIME*0.004);
    vec3 plate=vec3(0.020,0.010,0.010)*(0.5+h);
    float hot=1.0-smoothstep(0.02,0.24,cr);
    vec3 lava=mix(vec3(0.62,0.04,0.005),vec3(1.7,0.62,0.12),smoothstep(0.35,1.0,hot*(0.65+0.6*h)));
    c=mix(plate,lava,hot*0.92); c+=vec3(0.30,0.05,0.01)*(1.0-smoothstep(0.0,0.6,cr))*0.35;
    c+=vec3(0.10,0.020,0.006)*n2z(p*0.012+TIME*0.003);
  }
  c=mix(HORC,c,far*below);
  c=mix(c,sky,smoothstep(-0.06,0.10,d.y));
  c*=uM[0].y;
  gl_FragColor=vec4(c,1.0);
}
"#;

/// Instanced: dots of a level. Little pearls that glint as light passes over them.
pub const DOT_VS: &str = r#"
attribute vec3 a_pos; attribute vec3 a_nrm; attribute vec2 a_uv; attribute vec4 a_col;
attribute vec4 i_a;
uniform mat4 uVP; uniform mat4 uW;
varying highp vec3 vP; varying mediump vec3 vN; varying mediump float vG;
void main(){
  float s=uM[1].x*i_a.w;
  vec3 c=vec3(i_a.x,i_a.y+0.035*sin(TIME*2.4+i_a.x*0.9+i_a.z*0.7),i_a.z);
  vec3 p=c+a_pos*s; vP=p; vN=a_nrm;
  vG=pow(0.5+0.5*sin(TIME*1.5-(i_a.x+i_a.z)*0.42),14.0);
  gl_Position=uVP*vec4(p,1.0);
}
"#;
pub const DOT_FS: &str = r#"
varying highp vec3 vP; varying mediump vec3 vN; varying mediump float vG;
void main(){
  if(MIRROR>0.5&&vP.y<0.0) discard;
  vec3 V=normalize(CAM-vP), N=normalize(vN); float nv=max(dot(N,V),0.0);
  vec3 c=uM[0].rgb*(0.95+0.75*nv)+envmap(reflect(-V,N),0.15)*0.35+uM[0].rgb*pow(max(1.0-nv,0.0),2.0)*0.8;
  c*=1.0+vG*1.6;
  // (small pictures: a soft rim, and marked in the alpha to be left alone by the edge
  // smoothing, which would turn such small dots into crosses)
  c*=mix(1.0,smoothstep(0.0,0.6,nv),uM[1].y);
  gl_FragColor=vec4(c,1.0-uM[1].y*(1.0-DIRECT));
}
"#;

/// Instanced camera-facing sprites: glows, sparks, rings, flames, smoke, stars.
pub const FX_VS: &str = r#"
attribute vec3 a_pos; attribute vec3 a_nrm; attribute vec2 a_uv; attribute vec4 a_col;
attribute vec4 i_a; attribute vec4 i_b; attribute vec4 i_c;
uniform mat4 uVP; uniform mat4 uW;
varying mediump vec2 vQ; varying mediump vec4 vC; varying mediump vec4 vK;
void main(){
  vec2 q=a_pos.xy; vQ=q; vC=i_b; vK=i_c;
  q.x*=i_c.z; float c=cos(i_c.y), s=sin(i_c.y); q=vec2(q.x*c-q.y*s,q.x*s+q.y*c);
  vec3 r=uW[0].xyz, u=uW[1].xyz;
  vec3 p=i_a.xyz+(i_c.x>1.5&&i_c.x<2.5?vec3(q.x,0.0,q.y):r*q.x+u*q.y)*i_a.w;
  gl_Position=uVP*vec4(p,1.0);
}
"#;
/// i_c: kind (0 glow, 1 spark, 2 floor ring, 3 flame, 4 smoke, 5 four-point star, 6 snow),
/// turn, width, seed
pub const FX_FS: &str = r#"
varying mediump vec2 vQ; varying mediump vec4 vC; varying mediump vec4 vK;
uniform sampler2D tNoise;
void main(){
  float r=length(vQ); float k=vK.x; float a=0.0; vec3 c=vC.rgb; float solid=0.0;
  if(k<0.5){ a=exp(-r*r*4.5)-0.011; }
  else if(k<1.5){ a=(1.0-smoothstep(0.15,1.0,r)); a*=a; c+=vec3(0.8)*exp(-r*r*18.0); }
  else if(k<2.5){ float w=0.10; a=exp(-pow((r-0.82)/w,2.0))+0.10*(1.0-smoothstep(0.7,0.85,r)); a*=step(r,1.0); }
  else if(k<3.5){
    vec2 q=vQ; float n=texture2D(tNoise,vec2(q.x*0.16+vK.w,q.y*0.13-TIME*0.62-vK.w)).r;
    float h=q.y*0.5+0.5; q.x+=(n-0.5)*h*1.1;
    float w=0.62*(1.0-h)*smoothstep(-0.05,0.25,h)+0.02;
    a=(1.0-smoothstep(w*0.35,w,abs(q.x)))*smoothstep(0.0,0.12,h)*(1.0-smoothstep(0.55,1.0,h+n*0.35));
    c=mix(c,vec3(2.0,1.45,0.55),(1.0-h)*smoothstep(0.7,0.1,abs(q.x)/w)*0.8);
  }
  else if(k<4.5){ float n=texture2D(tNoise,vQ*0.14+vK.w).r; a=(1.0-smoothstep(0.2,1.0,r+(n-0.5)*0.9))*0.5; solid=0.8; }
  else if(k<5.5){ vec2 q=abs(vQ); a=0.018/(q.x*q.y*9.0+0.018)*(1.0-smoothstep(0.3,1.0,r)); }
  else { a=(1.0-smoothstep(0.35,1.0,r)); }
  a=clamp(a,0.0,1.0)*vC.a;
  if(DIRECT>0.5) c=aces(c);
  gl_FragColor=vec4(c*a,a*solid);
}
"#;

pub const POST_VS: &str = r#"
attribute vec3 a_pos; attribute vec3 a_nrm; attribute vec2 a_uv; attribute vec4 a_col;
varying highp vec2 vU;
void main(){ gl_Position=vec4(a_pos.xy,0.0,1.0); vU=a_pos.xy*0.5+0.5; }
"#;

/// Bloom, on the way down: keep what's bright (first step only), halve and soften.
pub const DOWN_FS: &str = r#"
varying highp vec2 vU; uniform sampler2D tA; uniform highp vec4 uP[4];
void main(){
  highp vec2 o=uP[0].xy;
  vec3 c=texture2D(tA,vU).rgb*4.0;
  c+=texture2D(tA,vU+o).rgb+texture2D(tA,vU-o).rgb+texture2D(tA,vU+vec2(o.x,-o.y)).rgb+texture2D(tA,vU-vec2(o.x,-o.y)).rgb;
  c*=0.125;
  if(uP[0].z>0.0){ c=min(c,vec3(12.0)); float b=max(c.r,max(c.g,c.b)); c*=smoothstep(uP[0].z*0.55,uP[0].z*1.6,b); }
  gl_FragColor=vec4(c,1.0);
}
"#;
pub const UP_FS: &str = r#"
varying highp vec2 vU; uniform sampler2D tA; uniform sampler2D tB; uniform highp vec4 uP[4];
void main(){
  highp vec2 o=uP[0].xy;
  vec3 c=texture2D(tA,vU+vec2(-o.x*2.0,0.0)).rgb+texture2D(tA,vU+vec2(o.x*2.0,0.0)).rgb+texture2D(tA,vU+vec2(0.0,o.y*2.0)).rgb+texture2D(tA,vU-vec2(0.0,o.y*2.0)).rgb;
  c+=2.0*(texture2D(tA,vU+o).rgb+texture2D(tA,vU-o).rgb+texture2D(tA,vU+vec2(o.x,-o.y)).rgb+texture2D(tA,vU-vec2(o.x,-o.y)).rgb);
  gl_FragColor=vec4(texture2D(tB,vU).rgb+c/12.0*uP[0].z,1.0);
}
"#;

/// The final picture. uP[0]: texel, bloom, exposure; uP[1]: vignette, grain, lens
/// fringe, time; uP[2]: tint rgb, fade to black; uP[3]: shock centre, radius, strength
/// (or, below 0, how far out of focus)
pub const FINAL_FS: &str = r#"
varying highp vec2 vU; uniform sampler2D tA; uniform sampler2D tB; uniform highp vec4 uP[4];
vec3 aces(vec3 x){ return clamp((x*(2.51*x+0.03))/(x*(2.43*x+0.59)+0.14),0.0,1.0); }
float lum(vec3 c){ return dot(c/(1.0+max(c.r,max(c.g,c.b))),vec3(0.3,0.59,0.11)); }
void main(){
  highp vec2 u=vU; vec2 q=u-0.5; float r2=dot(q,q);
  if(uP[3].w>0.001){ vec2 a=vec2(uP[0].y/uP[0].x,1.0); vec2 d=(u-uP[3].xy)*a; float l=length(d)+1e-4;
    float w=exp(-pow((l-uP[3].z)*16.0,2.0)); u-=d/l/a*w*uP[3].w*0.03; }
  vec3 c;
#if FXAA
  highp vec2 p=uP[0].xy;
  vec4 m4=texture2D(tA,u), nw=texture2D(tA,u+vec2(-p.x,-p.y)), ne=texture2D(tA,u+vec2(p.x,-p.y)), sw=texture2D(tA,u+vec2(-p.x,p.y)), se=texture2D(tA,u+p);
  vec3 m=m4.rgb;
  float lm=lum(m),a=lum(nw.rgb),b=lum(ne.rgb),d=lum(sw.rgb),e=lum(se.rgb);
  float solid=min(m4.a,min(min(nw.a,ne.a),min(sw.a,se.a)));
  float mn=min(lm,min(min(a,b),min(d,e))), mx=max(lm,max(max(a,b),max(d,e)));
  if(solid<0.5||mx-mn<max(0.05,mx*0.12)) c=m;
  else{
    vec2 g=vec2(-((a+b)-(d+e)),(a+d)-(b+e)); float rc=1.0/(min(abs(g.x),abs(g.y))+max((a+b+d+e)*0.03,0.008));
    g=clamp(g*rc,-8.0,8.0)*p;
    vec3 A=0.5*(texture2D(tA,u-g*0.1667).rgb+texture2D(tA,u+g*0.1667).rgb);
    vec3 B=A*0.5+0.25*(texture2D(tA,u-g*0.5).rgb+texture2D(tA,u+g*0.5).rgb);
    float lb=lum(B); c=(lb<mn||lb>mx)?A:B;
  }
#else
  float f=uP[1].z*r2;
  c=vec3(texture2D(tA,u+q*f).r,texture2D(tA,u).g,texture2D(tA,u-q*f).b);
#endif
  if(uP[3].w<0.0) c=mix(c,texture2D(tB,u).rgb*-uP[3].w*2.2,0.92);
  c+=texture2D(tB,u).rgb*uP[0].z;
  c*=uP[0].w*uP[2].rgb;
  c=aces(c);
  c=pow(c,vec3(0.92));
  c=mix(vec3(dot(c,vec3(0.3,0.59,0.11))),c,1.10);
  c*=1.0-r2*uP[1].x;
  float g=fract(sin(dot(vU*vec2(913.1,771.7)+uP[1].w,vec2(12.9898,78.233)))*43758.5453);
  c+=(g-0.5)*uP[1].y;
  gl_FragColor=vec4(c*uP[2].w,1.0);
}
"#;
