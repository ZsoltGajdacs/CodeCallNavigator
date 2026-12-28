#include <metal_stdlib>
using namespace metal;
struct Item { packed_float2 a,b; float tag; };
struct V {
    float4 position [[position]];
    float2 uv;
    float tag, length;
};
vertex V project(uint i [[vertex_id]], uint j [[instance_id]], device const Item *items [[buffer(0)]], constant float *view [[buffer(1)]]) {
    const float2 corners[] = {{0,0},{1,0},{0,1},{0,1},{1,0},{1,1}};
    Item item = items[j];
    float2 a=item.a, b=item.b, q=corners[i], p;
    V v;
    v.tag=item.tag;
    v.length=length(b-a);
    if(item.tag>=3) {
        p=mix(a,b,q);
        uint id=uint(item.tag)-3;
        v.uv=(float2(id%15,id/15)+q)/float2(15,view[6]);
        v.length=id==uint(view[4]) ? 2 : (id==uint(view[5]) ? 1 : 0);
    } else {
        float2 dir=normalize(b-a), side=float2(-dir.y,dir.x);
        if(item.tag==2) {
            v.uv=0;
            p=i==0 ? b : b-dir*7.0+side*(i==1 ? -3.2 : 3.2);
        } else {
            v.uv=mix(float2(-1.5),float2(v.length+1.5,1.5),q);
            p=a+dir*v.uv.x+side*v.uv.y;
        }
    }
    v.position=float4((p+float2(view[2],view[3]))/float2(view[0]*.5,-view[1]*.5)+float2(-1,1),0,1);
    return v;
}
fragment float4 paint(V v [[stage_in]], texture2d<float> atlas [[texture(0)]]) {
    constexpr sampler s(filter::linear);
    if(v.tag>=3) return atlas.sample(s,v.uv)+float4(.012,.065,.055,0)*v.length;
    if(v.tag<0) return float4(.04,.99,.67,1-smoothstep(.6,1.5,distance(v.uv,float2(clamp(v.uv.x,0.f,v.length),0))));
    if(v.tag==2) return float4(0.25,0.65,0.85,0.95);
    float d=length(float2(v.uv.x-clamp(v.uv.x,0.f,v.length),v.uv.y));
    float alpha=1-smoothstep(0.05,1.05,d);
    return float4(v.tag==1 ? float3(1,.65,.25) : float3(.25,.65,.85),alpha*.65);
}
