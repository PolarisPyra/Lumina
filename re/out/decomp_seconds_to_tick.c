=== FUN_140048bd0 140048bd0

int FUN_140048bd0(longlong param_1,double param_2)

{
  double dVar1;
  int iVar2;
  int iVar3;
  double dVar4;
  longlong *plVar5;
  double dVar6;
  
  iVar3 = 0;
  dVar4 = 0.0;
  dVar1 = DAT_140398708;
  for (plVar5 = *(longlong **)(param_1 + 0x358); plVar5 != *(longlong **)(param_1 + 0x360);
      plVar5 = plVar5 + 2) {
    iVar2 = *(int *)(*plVar5 + 0x20);
    dVar6 = ((double)(iVar2 - iVar3) / DAT_140398750) / ((dVar1 * DAT_140398650) / DAT_1403986f8) +
            dVar4;
    if (param_2 < dVar6) break;
    dVar1 = *(double *)(*plVar5 + 0x28);
    iVar3 = iVar2;
    dVar4 = dVar6;
  }
  return (int)((param_2 - dVar4) * DAT_140398750 * ((dVar1 * DAT_140398650) / DAT_1403986f8) +
              (double)iVar3);
}


=== FUN_140048b30 140048b30

double FUN_140048b30(longlong param_1,int param_2)

{
  double dVar1;
  int iVar2;
  int iVar3;
  longlong *plVar4;
  double dVar5;
  double dVar6;
  
  dVar6 = 0.0;
  iVar3 = 0;
  dVar1 = DAT_140398708;
  for (plVar4 = *(longlong **)(param_1 + 0x358); plVar4 != *(longlong **)(param_1 + 0x360);
      plVar4 = plVar4 + 2) {
    iVar2 = *(int *)(*plVar4 + 0x20);
    if (param_2 < iVar2) break;
    dVar5 = dVar1 * DAT_140398650;
    dVar1 = *(double *)(*plVar4 + 0x28);
    dVar6 = dVar6 + ((double)(iVar2 - iVar3) / DAT_140398750) / (dVar5 / DAT_1403986f8);
    iVar3 = iVar2;
  }
  return ((double)(param_2 - iVar3) / DAT_140398750) / ((dVar1 * DAT_140398650) / DAT_1403986f8) +
         dVar6;
}


