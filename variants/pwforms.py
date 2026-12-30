# Text of the signed extadd forms from the low and the high parts of each pair
V='simd<u8, 16>'
def f(name,src,n,get,wide,of):
    x=', '.join(f'x[{2*i}].to_{wide}()' for i in range(n)); y=', '.join(f'x[{2*i+1}].to_{wide}()' for i in range(n))
    s={'i8':'i8x16','i16':'i16x8'}[src]; d={'i16':'i16x8','i32':'i32x4'}[wide]
    return f'''@inline(always) @overflow(wrap) priv fn {name}(a: {V}) -> {V} {{
  let x: [{src}; {2*n}] = std.simd.{s}.to_array({get}(a))
  {of}(std.simd.{d}.from_array([{x}]) + std.simd.{d}.from_array([{y}]))
}}
'''
FORMS={'i16x8_extadd_pairwise_i8x16_s':f('i16x8_extadd_pairwise_i8x16_s','i8',8,'i8s','i16','of_i16'),
       'i32x4_extadd_pairwise_i16x8_s':f('i32x4_extadd_pairwise_i16x8_s','i16',4,'i16s','i32','of_i32')}
def apply(s):
    import re
    for n,t in FORMS.items():
        s,k=re.subn(r'@inline\(always\) @overflow\(wrap\) priv fn '+n+r'\(.*\}\n',lambda m:t,s); assert k==1,n
    return s
if __name__=='__main__':
    import sys
    p=sys.argv[1]; t=apply(open(p).read()); open(p,'w').write(t)
