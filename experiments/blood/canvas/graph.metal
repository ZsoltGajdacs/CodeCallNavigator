#include <metal_stdlib>
using namespace metal;
struct Item { packed_float2 a,b; float tag; };
struct V {
    float4 position [[position]];
    float2 uv;
    float tag, length;
};
vertex V project(uint i [[vertex_id]], uint j [[instance_id]], device const Item *items [[buffer(0)]]) {
    const float2 corners[] = {{0,0},{1,0},{0,1},{0,1},{1,0},{1,1}};
    Item item = items[j];
    float2 a=item.a, b=item.b, q=corners[i], p;
    V v;
    v.tag=item.tag;
    v.length=length(b-a);
    if(item.tag>=3) {
        p=mix(a,b,q);
        uint id=uint(item.tag)-3;
        v.uv=(float2(id%20,id/20)+q)/float2(20,15);
    } else {
        float2 dir=normalize(b-a), side=float2(-dir.y,dir.x);
        if(item.tag==2) {
            v.uv=0;
            p=i==0 ? b : b-dir*3.5+side*(i==1 ? -1.5 : 1.5);
        } else {
            v.uv=mix(float2(-1.5),float2(v.length+1.5,1.5),q);
            p=a+dir*v.uv.x+side*v.uv.y;
        }
    }
    v.position=float4((p+float2(328,117))/float2(950,-550)+float2(-1,1),0,1);
    return v;
}
fragment float4 paint(V v [[stage_in]], texture2d<float> atlas [[texture(0)]]) {
    constexpr sampler s(filter::linear);
    if(v.tag>=3) return atlas.sample(s,v.uv);
    if(v.tag==2) return float4(0.25,0.65,0.85,0.95);
    float d=length(float2(v.uv.x-clamp(v.uv.x,0.f,v.length),v.uv.y));
    float alpha=1-smoothstep(0.05,1.05,d);
    return float4(v.tag==1 ? float3(1,.65,.25) : float3(.25,.65,.85),alpha*.65);
}
