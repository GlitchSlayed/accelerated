// Floodwall's storm break and the Ravel stadium's blue hour.
// Directional shading avoids a seam through the sky at the back of the dome.
#import bevy_pbr::forward_io::VertexOutput
#import bevy_pbr::mesh_view_bindings::globals

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> mood: vec4<f32>;

fn hash2(q:vec2<f32>)->f32 {
    var p=fract(q.xyx*vec3<f32>(0.11369,0.13787,0.12741));
    p+=dot(p,p.yzx+vec3<f32>(14.837));
    return fract((p.x+p.y)*p.z);
}
fn field(q:vec2<f32>)->f32 {
    let i=floor(q);
    let f=fract(q);
    let s=f*f*(3.0-2.0*f);
    let a=mix(hash2(i), hash2(i+vec2<f32>(1.0,0.0)),s.x);
    let b=mix(hash2(i+vec2<f32>(0.0,1.0)), hash2(i+vec2<f32>(1.0)),s.x);
    return mix(a,b,s.y);
}
fn stream(x:vec2<f32>)->f32 {
    var p=x;
    var sum=0.0;
    var weight=0.523;
    let twist=mat2x2<f32>(vec2<f32>(1.816,0.958),vec2<f32>(-0.958,1.816));
    for (var i=0;i<6;i++) {
        sum+=weight*field(p);
        p=twist*p+vec2<f32>(12.7,4.93);
        weight*=0.487;
    }
    return sum;
}
// Siltglass: a breaking maritime squall, with a low luminous gap between
// the storm shelf and thin scalloped high clouds. Evaluated on a direction.
fn salt_sky(d:vec3<f32>)->vec3<f32> {
    let high=max(d.y,0.0);
    let sun=normalize(vec3<f32>(0.33,0.31,-1.0));
    let dot_sun=saturate(dot(d,sun));
    let uv=d.xz/(high+0.128);
    let far=stream(uv*vec2<f32>(1.33,1.6)+vec2<f32>(4.78,9.27));
    let low=stream(uv*vec2<f32>(1.8,1.4)+vec2<f32>(0.91,far*0.65));
    let rib=stream(uv*vec2<f32>(5.1,8.4));
    let sea=vec3<f32>(0.12,0.22,0.292);
    let horizon=vec3<f32>(1.08,0.892,0.75);
    let zenith=vec3<f32>(0.047,0.112,0.242);
    let sky=mix(horizon,zenith,pow(high,0.54));
    let rim=pow(dot_sun,11.0);
    let shelf=low*0.59+far*0.36+rib*0.16+0.127*d.x;
    let cloud=smoothstep(0.38,0.58,shelf-0.115*rim);
    let edge=1.0-smoothstep(0.0,0.143,abs(shelf-0.504-0.115*rim));
    let ray=stream(vec2<f32>(d.x*28.0+high*5.3,d.z*1.37));
    let haze=pow(1.0-high,2.6);
    let wet=mix(vec3<f32>(0.062,0.091,0.152),vec3<f32>(0.481,0.468,0.585),saturate(low*1.18-rib*0.38));
    var col=mix(sky,wet,cloud);
    col+=vec3<f32>(1.0,0.87,0.771)*(1.63*edge*rim+0.33*haze*ray);
    col+=vec3<f32>(1.0,0.71,0.493)*(pow(dot_sun,35.0)*0.938+pow(dot_sun,353.0)*2.5+smoothstep(0.99971,0.99980,dot_sun)*8.2)*(1.0-cloud*0.87);
    return mix(sea,col,smoothstep(-0.063,0.05,d.y));
}

// The electric blue gap drifts behind a lower ceiling of rain. No
// screen-space drops: the opening stays anchored to the transit cut.
fn cut_sky(d:vec3<f32>)->vec3<f32>{
    let up=max(d.y,0.0);
    let q=d.xz/(up+0.17);
    let drift=globals.time*0.011;
    let low=stream(q*vec2<f32>(1.1,2.35)+vec2<f32>(drift*1.96,4.37));
    let high=stream(q*vec2<f32>(1.98,3.52)+vec2<f32>(drift*0.61,low));
    let fringe=stream(q*vec2<f32>(6.0,14.0)+vec2<f32>(drift*2.54,12.3));
    let layer=low*0.49+high*0.41+fringe*0.1;
    let rim=pow(saturate(dot(d,normalize(vec3<f32>(-0.46,0.64,-1.0)))),10.);
    let edge=layer-0.117*rim;
    let pocket=1.0-smoothstep(0.33,0.521,edge);
    let glow=exp(-28.0*abs(edge-0.434));
    let blue=vec3<f32>(0.11,0.59,0.93);
    let brass=vec3<f32>(0.61,0.19,0.063);
    let tint=mix(brass,blue,0.5+0.5*sin(d.x*7.6+d.z*2.4));
    let veil=exp(-4.4*up);
    let rain=stream(vec2<f32>(d.x*11.4+up*3.2,d.z*11.4+drift*0.7));
    let cloud=vec3<f32>(0.009,0.014,0.035)+vec3<f32>(0.037,0.063,0.084)*(1.0-low);
    let col=cloud+blue*(0.065+0.31*rim)*pocket+blue*(0.13+0.7*rim)*glow+veil*(0.32+0.47*rain)*tint;
    return mix(vec3<f32>(0.023,0.038,0.062),col,smoothstep(-0.067,0.06,d.y));
}

// Oblique crescent through the old archive's ventilation well.
fn archive_sky(d:vec3<f32>)->vec3<f32>{
    let up=max(d.y,0.);
    let p=d.xz/(up+0.088);
    let zenith=vec3<f32>(0.009,0.014,0.038);
    let disk=normalize(vec3<f32>(-0.042,1.,-0.063));
    let occluder=normalize(vec3<f32>(-0.058,1.,-0.03));
    let radius=length(d-disk);
    let front=length(d-occluder);
    let glow=vec3<f32>(1.38,0.672,0.32);
    let sky=vec3<f32>(0.269,0.391,0.583);
    let veil=stream(p*vec2<f32>(2.81,3.91)+vec2<f32>(5.2,0.96));
    let rift=stream(p*vec2<f32>(16.,5.4)+vec2<f32>(0.79,0.94));
    let rim=exp(-55.*abs(radius-0.191));
    let sun=1.-smoothstep(0.19,0.193,radius);
    let night=1.-smoothstep(0.185,0.189,front);
    let dusk=zenith+sky*(0.64+veil*0.53)*exp(-up*4.1);
    let halo=glow*(1.32*rim+4.4*sun+0.32*exp(-6.7*radius));
    let corona=exp(-76.*abs(front-0.186));
    let disk_light=mix(dusk+halo,zenith*0.57,night)+glow*corona*0.53;
    let vapor=smoothstep(0.55,0.77,veil*0.73+rift*0.27);
    return mix(disk_light,sky*0.16+glow*0.08,vapor*0.69);
}

fn ceiling(d:vec3<f32>)->vec3<f32> {
    if mood.y < -0.5 {return archive_sky(d);}
    if mood.x < -0.5 {return cut_sky(d);}
    if mood.z>0.5 { return salt_sky(d); }
    let blue=mood.x;
    let port=mood.y;
    let up=max(d.y,0.0);
    let sun=normalize(mix(normalize(mix(vec3<f32>(-0.382,0.326,-1.0),vec3<f32>(-0.459,0.249,-1.0),blue)),normalize(vec3<f32>(-0.58,0.56,-1.0)),port));
    let mu=max(dot(d,sun),0.0);
    let mist=exp(-up*4.06);
    let air=mix(mix(vec3<f32>(0.023,0.087,0.184),vec3<f32>(0.0042,0.012,0.047),blue),vec3<f32>(0.003,0.032,0.098),port);
    let warm=mix(mix(vec3<f32>(1.19,0.509,0.228),vec3<f32>(0.627,0.218,0.181),blue),vec3<f32>(1.32,1.06,0.78),port);
    let frost=mix(mix(vec3<f32>(0.5,0.75,1.0),vec3<f32>(0.391,0.753,1.098),blue),vec3<f32>(0.24,0.852,1.8),port);
    let dusk=mix(mix(vec3<f32>(0.57,0.596,0.642), vec3<f32>(0.152,0.189,0.301),blue),vec3<f32>(0.32,0.471,0.68),port);
    var col=mix(air,dusk,mist);
    let star=d.xz/(abs(d.y)+0.09)*337.0;
    let grain=hash2(floor(star));
    let dust=(1.0-smoothstep(0.052,0.32,length(fract(star)-0.5)))*step(0.991,grain);
    col+=frost*dust*(0.08+0.23*blue)*smoothstep(0.22,0.54,up);
    col+=warm*(0.44*pow(mu,7.0)+0.59*pow(mu,59.0));
    // A soft gas mantle, with a narrow rim at its grazing angle. Clouds
    // crossing in front ground its apparent scale in the direction of travel.
    let orb=normalize(mix(normalize(mix(vec3<f32>(-0.076,0.649,-1.0),vec3<f32>(-0.14,0.76,-1.0),blue)),normalize(vec3<f32>(0.39,0.84,-1.0)),port));
    let delta=d-orb;
    let radius=mix(mix(0.215,0.278,blue),0.505,port);
    let edge=length(delta)/radius;
    let height=sqrt(max(1.0-edge*edge,0.0));
    let shade=normalize(delta/radius-orb*height);
    let curl=stream(shade.xy*3.67);
    let latitude=dot(shade,normalize(vec3<f32>(0.244,0.86,-0.375)))+0.084*curl;
    let streak=stream(vec2<f32>(shade.x*6.0,latitude*76.0));
    let layer=0.493+0.137*sin(latitude*104.0+curl*7.42)+0.39*streak;
    let angle=max(dot(shade,normalize(vec3<f32>(-0.905,-0.392,0.074))),0.0);
    let daylight=pow(angle,0.74);
    let surface=mix(vec3<f32>(0.026,0.072,0.113),vec3<f32>(0.631,0.861,0.938),layer*daylight)+0.42*daylight*daylight*warm;
    let corona=exp(-abs(edge-1.0)*41.0);
    // Morning over the freight port: an ice-blue atmospheric rim.
    col+=port*frost*exp(-abs(edge-1.0)*11.0)*0.39;
    col=mix(col,surface, (1.0-smoothstep(0.998,1.003,edge))*0.94);
    col+=frost*corona*(0.56+daylight*0.41);
    let axis=normalize(vec3<f32>(0.284,0.862,0.732));
    let ray=dot(orb,axis)/min(dot(d,axis),-0.0001);
    let r=length(ray*d-orb)/radius;
    let plane=(smoothstep(1.16,1.2,r)-smoothstep(2.12,2.18,r))*step(0.22,ray);
    let band=(0.4+0.39*field(vec2<f32>(r*107.0,5.31)))*(1.0-0.91*(smoothstep(1.47,1.49,r)-smoothstep(1.56,1.58,r)));
    let occluded=step(1.0,ray)*(1.0-step(1.0,edge));
    col=mix(col,frost*0.62+0.25*warm,plane*band*(1.0-occluded)*0.76);
    // Backlit broken cloud deck; the offset sample approximates direct
    // occlusion while a high veil picks up the sun in ragged gaps.
    let q=d.xz/(0.18+up)*vec2<f32>(2.24,2.63)+vec2<f32>(2.7,-1.24);
    let warp=stream(q*0.847);
    let bank_uv=q+vec2<f32>(warp,warp*0.49);
    let bed=stream(bank_uv*2.2);
    let high=stream(q*vec2<f32>(7.94,18.27));
    let amount=bed*0.69+warp*0.26+high*0.09;
    let fog=smoothstep(0.441,0.643,amount-0.13*port)*(1.0-smoothstep(0.18,0.58,up)*0.76);
    let slope=saturate((bed-stream(bank_uv*2.2-vec2<f32>(0.048,0.083)))*3.71+0.46);
    let deck=mix(air*0.61,frost*(0.164+0.11*(1.0-blue)),slope)
        +warm*(0.12+0.815*slope)*pow(mu,14.0);
    col=mix(col,deck,fog*0.96);
    col+=warm*pow(mu,29.0)*(0.54*pow(1.0-abs(fog-0.47),3.0)+0.042);
    col+=warm*(0.68*pow(mu,260.0)+4.05*pow(mu,2840.0)+7.28*smoothstep(0.99982,0.9999,mu))*(1.0-fog*0.92);
    return mix(dusk*0.42,col,smoothstep(-0.052,0.047,d.y));
}
// Small crosswind glints over long swells below the drain deck. This
// surface is scenery only, well below the court's recovery threshold.
fn basin(xz:vec2<f32>)->vec3<f32> {
    let broad=field(xz*vec2<f32>(0.067,0.109));
    let crests=field(xz*vec2<f32>(0.87,5.44)+vec2<f32>(0.0,broad*6.2));
    let ripple=field(xz*vec2<f32>(0.18,1.78)+vec2<f32>(broad*3.5,0.0));
    let glint=smoothstep(0.7,0.89,crests*0.37+ripple*0.48+broad*0.24);
    let deep=mix(vec3<f32>(0.025,0.07,0.094),vec3<f32>(0.138,0.243,0.272),0.37*crests+0.47*broad);
    let shine=vec3<f32>(0.84,0.808,0.706)*glint*mix(0.18,0.84,smoothstep(-37.0,15.0,xz.x));
    return mix(deep+shine,vec3<f32>(0.12,0.22,0.292),smoothstep(34.0,138.0,length(xz)));
}
@fragment
fn fragment(in:VertexOutput)->@location(0) vec4<f32>{
    if mood.w>0.5 {return vec4<f32>(basin(in.world_position.xz),1.0);}
    return vec4<f32>(ceiling(-normalize(in.world_normal)),1.0);
}
