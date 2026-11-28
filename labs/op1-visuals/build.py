import json, pathlib, re
d=pathlib.Path(__file__).parent
order=["tape","tombola","vu","keyboard","robot","cow","rocket","speaker","spring","planet","radio","flower"]
art=[]
for n in order:
    f=d/"svg"/f"{n}.svg"
    if f.exists():
        s=f.read_text(); s=re.sub(r"<!--.*?-->","",s,flags=re.S); s=re.sub(r'\s(width|height)="[^"]*"',"",s,count=2)
        art.append({"name":n,"svg":s})
(d/"index.html").write_text((d/"template.html").read_text().replace("__ART__",json.dumps(art)))
print(len(art),"drawings", (d/"index.html").stat().st_size//1024,"KB")
