#!/usr/bin/env python3
"""Computes the worked examples for the accountant/CA review pack (WP0.8) with the oracle rules. Writes JSON to stdout."""
import json, sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from gen_vectors import sale, post, cogs, rnd
from fractions import Fraction as F
def inr(p):
    neg=p<0; a=abs(p); r,q=divmod(a,100); s=str(r)
    if len(s)>3:
        h,t=s[:-3],s[-3:]; parts=[]
        while h: parts.insert(0,h[-2:]); h=h[:-2]
        s=",".join(parts)+","+t
    return ("-" if neg else "")+s+"."+f"{q:02d}"
items=[("Basmati Rice 5 kg","1",1,1,52000,0,500),("Sunflower Oil 1 L","2",2,1,14800,600,500),("Tur Dal (loose) 1.250 kg","1.250 kg",1250,1000,14200,0,0),
       ("Biscuits 800 g","1",1,1,8000,0,1800),("Butter 500 g","1",1,1,28500,0,500),("Iodised Salt 1 kg","2",2,1,2800,0,0)]
inp={"round_mode":"rupee","lines":[dict(unit_price=i[4],qty_base=i[2],factor=i[3],discount=i[5],rate_bps=i[6],inclusive=True) for i in items]}
s=sale(inp); COGS=102000
j=post(dict(inp,cogs_total=COGS))["journal"]
ex1={"lines":[[i[0],i[1],inr(i[4]),inr(-i[5]) if i[5] else "-",f"{i[6]/100:g}%",inr(r["taxable"]),inr(r["cgst"]),inr(r["sgst"]),inr(r["total"])] for i,r in zip(items,s["lines"])],
     "totals":[inr(s["taxable"]),inr(s["cgst"]),inr(s["sgst"]),inr(s["total_before_round"]),inr(s["round_off"]),inr(s["total"])],
     "journal":[[x["account"],inr(x["debit"]) if x["debit"] else "",inr(x["credit"]) if x["credit"] else ""] for x in sorted(j,key=lambda x:(x["credit"]>0,x["account"]))],"cogs":inr(COGS)}
# return of one oil at the net price paid (14,800 - 3.00 discount share = 14,500) vs proportional share of the original line
orig=sale({"round_mode":"none","lines":[dict(unit_price=14800,qty_base=2,factor=1,discount=600,rate_bps=500,inclusive=True)]})["lines"][0]
ret=sale({"round_mode":"none","lines":[dict(unit_price=14500,qty_base=-1,factor=1,discount=0,rate_bps=500,inclusive=True)]})["lines"][0]
ex2={"orig":[inr(orig["taxable"]),inr(orig["cgst"]),inr(orig["sgst"]),inr(orig["total"])],
     "half":[inr(orig["taxable"]/2) if False else f"{orig['taxable']/200:.3f}",f"{orig['cgst']/200:.3f}",f"{orig['sgst']/200:.3f}",inr(orig["total"]//2)],
     "ret":[inr(ret["taxable"]),inr(ret["cgst"]),inr(ret["sgst"]),inr(ret["total"])]}
# purchase with free quantity and trade discount
paid,free,rate=100,10,6000; gross=paid*rate; disc=gross*5//100; net=gross-disc; gst=rnd(F(net*500,10000)); lot_total=net; recv=paid+free
sold=3; c=cogs({"total_cost":lot_total,"qty_base":sold,"received_qty_base":recv})["cogs"]
ex3={"gross":inr(gross),"disc":inr(disc),"net":inr(net),"gst":inr(gst),"payable":inr(net+gst),"units":recv,"per_unit":f"{net/recv/100:.4f}","sold":sold,"cogs":inr(c),"remaining_value":inr(lot_total-c)}
print(json.dumps({"ex1":ex1,"ex2":ex2,"ex3":ex3}))
