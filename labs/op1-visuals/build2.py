import json, pathlib, re
d=pathlib.Path(__file__).parent
order=["spring","tape","vu","tombola","flower","rocket","planet","speaker"]
art=[]
for n in order:
    s=(d/"svg"/f"{n}.svg").read_text(); s=re.sub(r'\s(width|height)="[^"]*"',"",s,count=2); art.append({"name":n,"svg":s})
html=(d/"template2.html").read_text().replace("__ART__",json.dumps(art)).replace("__RIGS__",(d/"rigs.js").read_text())
(d/"objects.html").write_text(html); print(len(html)//1024,"KB")
