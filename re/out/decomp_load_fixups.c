=== FUN_14004da40 14004da40

longlong * FUN_14004da40(longlong *param_1,longlong *param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong lVar5;
  longlong lVar6;
  longlong *plVar7;
  longlong *plVar8;
  longlong *plVar9;
  longlong *plVar10;
  longlong lVar11;
  
  plVar8 = param_1;
  if (param_1 == param_2) {
    return param_2;
  }
  while (plVar8 = plVar8 + 2, plVar8 != param_2) {
    lVar4 = *plVar8;
    lVar5 = plVar8[1];
    *plVar8 = 0;
    plVar8[1] = 0;
    if (*(int *)(lVar4 + 0x20) < *(int *)(*param_1 + 0x20)) {
      FUN_14004e370(param_1,plVar8,plVar8 + 2);
      plVar9 = (longlong *)param_1[1];
      param_1[1] = lVar5;
      *param_1 = lVar4;
    }
    else {
      lVar11 = plVar8[-2];
      plVar10 = plVar8;
      plVar9 = plVar8;
      if (*(int *)(lVar4 + 0x20) < *(int *)(lVar11 + 0x20)) {
        do {
          plVar10 = plVar9 + -2;
          lVar6 = plVar9[-1];
          plVar9[-1] = 0;
          *plVar10 = 0;
          plVar7 = (longlong *)plVar9[1];
          *plVar9 = lVar11;
          plVar9[1] = lVar6;
          if (plVar7 != (longlong *)0x0) {
            LOCK();
            plVar1 = plVar7 + 1;
            lVar11 = *plVar1;
            *(int *)plVar1 = (int)*plVar1 + -1;
            UNLOCK();
            if ((int)lVar11 == 1) {
              (**(code **)*plVar7)(plVar7);
              LOCK();
              piVar2 = (int *)((longlong)plVar7 + 0xc);
              iVar3 = *piVar2;
              *piVar2 = *piVar2 + -1;
              UNLOCK();
              if (iVar3 == 1) {
                (**(code **)(*plVar7 + 8))(plVar7);
              }
            }
          }
          lVar11 = plVar9[-4];
          plVar9 = plVar10;
        } while (*(int *)(lVar4 + 0x20) < *(int *)(lVar11 + 0x20));
      }
      plVar9 = (longlong *)plVar10[1];
      plVar10[1] = lVar5;
      *plVar10 = lVar4;
    }
    if (plVar9 != (longlong *)0x0) {
      LOCK();
      plVar10 = plVar9 + 1;
      lVar4 = *plVar10;
      *(int *)plVar10 = (int)*plVar10 + -1;
      UNLOCK();
      if ((int)lVar4 == 1) {
        (**(code **)*plVar9)(plVar9);
        LOCK();
        piVar2 = (int *)((longlong)plVar9 + 0xc);
        iVar3 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar9 + 8))(plVar9);
        }
      }
    }
  }
  return param_2;
}


=== FUN_14004a8b0 14004a8b0

void FUN_14004a8b0(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  undefined8 *puVar2;
  longlong *plVar3;
  
  puVar2 = (undefined8 *)(param_1 + 0x328);
  if (*param_2 != 0) {
    puVar2 = (undefined8 *)(*param_2 + 0x58);
  }
  plVar1 = (longlong *)puVar2[1];
  for (plVar3 = (longlong *)*puVar2; plVar3 != plVar1; plVar3 = plVar3 + 2) {
    *(int *)(param_1 + 0x418) = *(int *)(param_1 + 0x418) + 1;
    *(undefined4 *)(*plVar3 + 0x20) = *(undefined4 *)(param_1 + 0x418);
    FUN_14004a8b0(param_1,plVar3);
  }
  return;
}


=== FUN_14004a930 14004a930

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

int FUN_14004a930(longlong param_1,longlong *param_2,int param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  longlong *plVar6;
  int iVar7;
  int *piVar8;
  longlong *plVar9;
  undefined8 *puVar10;
  undefined1 auStack_68 [32];
  int local_48 [2];
  longlong local_40;
  longlong *plStack_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  puVar10 = (undefined8 *)(param_1 + 0x328);
  if (*param_2 != 0) {
    puVar10 = (undefined8 *)(*param_2 + 0x58);
  }
  plVar4 = (longlong *)puVar10[1];
  for (plVar9 = (longlong *)*puVar10; plVar9 != plVar4; plVar9 = plVar9 + 2) {
    if (plVar9[1] != 0) {
      LOCK();
      piVar1 = (int *)(plVar9[1] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    local_40 = *plVar9;
    plStack_38 = (longlong *)plVar9[1];
    piVar1 = (int *)(local_40 + 0x4c);
    local_48[0] = FUN_14004a930(param_1,&local_40,param_3);
    plVar6 = plStack_38;
    piVar8 = local_48;
    if (local_48[0] < *piVar1) {
      piVar8 = piVar1;
    }
    iVar7 = *piVar8;
    if (*piVar8 < param_3) {
      iVar7 = param_3;
    }
    if (plStack_38 != (longlong *)0x0) {
      LOCK();
      plVar2 = plStack_38 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plStack_38)(plStack_38);
        LOCK();
        piVar1 = (int *)((longlong)plVar6 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar6 + 8))(plVar6);
        }
      }
    }
    param_3 = iVar7;
  }
  return param_3;
}


=== FUN_1400cfeb0 1400cfeb0

undefined1 FUN_1400cfeb0(longlong param_1)

{
  longlong lVar1;
  char cVar2;
  
  if (*(longlong *)(*(longlong *)(param_1 + 400) + 0x30) -
      *(longlong *)(*(longlong *)(param_1 + 400) + 0x28) >> 4 != 0) {
    FUN_1401643b8(param_1,0,0x7002,0);
  }
  cVar2 = FUN_1400f02d0(*(undefined8 *)(param_1 + 400));
  if (cVar2 == '\0') {
    return 0;
  }
  lVar1 = *(longlong *)(param_1 + 0x218);
  FUN_14006ed30(param_1 + 0x218,param_1 + 0x218,*(undefined8 *)(lVar1 + 8));
  *(longlong *)(lVar1 + 8) = lVar1;
  *(longlong *)lVar1 = lVar1;
  *(longlong *)(lVar1 + 0x10) = lVar1;
  *(undefined8 *)(param_1 + 0x220) = 0;
  FUN_1400c30f0(param_1 + 0x228);
  FUN_14004a460(*(undefined8 *)(param_1 + 0x180));
  return 1;
}


=== FUN_14008cde0 14008cde0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

longlong * FUN_14008cde0(longlong param_1,longlong *param_2,longlong *param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong lVar4;
  longlong lVar5;
  longlong *plVar6;
  longlong lVar7;
  longlong lVar8;
  longlong lVar9;
  undefined1 auStack_78 [32];
  undefined4 local_58;
  longlong *local_50;
  longlong local_48;
  longlong *plStack_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_78;
  local_58 = 0;
  *param_2 = 0;
  param_2[1] = 0;
  local_50 = param_2;
  FUN_14006ec10(param_2,*param_3);
  local_58 = 1;
  *(int *)(*param_2 + 0x40) =
       (int)((DAT_1403986d0 / *(double *)(param_1 + 0xa8)) * (double)*(int *)(*param_2 + 0x40));
  lVar4 = *(longlong *)(*param_3 + 0xa8);
  for (lVar8 = *(longlong *)(*param_3 + 0xa0); lVar8 != lVar4; lVar8 = lVar8 + 0x10) {
    local_48 = 0;
    plStack_40 = (longlong *)0x0;
    FUN_14008cde0(param_1,&local_48,lVar8);
    lVar7 = 0;
    lVar5 = param_2[1];
    lVar9 = 0;
    if (lVar5 != 0) {
      lVar7 = *param_2;
      LOCK();
      *(int *)(lVar5 + 0xc) = *(int *)(lVar5 + 0xc) + 1;
      UNLOCK();
      lVar9 = lVar5;
    }
    *(longlong *)(local_48 + 0x70) = lVar7;
    plVar6 = *(longlong **)(local_48 + 0x78);
    *(longlong *)(local_48 + 0x78) = lVar9;
    if (plVar6 != (longlong *)0x0) {
      LOCK();
      piVar1 = (int *)((longlong)plVar6 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar6 + 8))();
      }
    }
    lVar5 = *param_2;
    plVar6 = *(longlong **)(lVar5 + 0x60);
    if (plVar6 == *(longlong **)(lVar5 + 0x68)) {
      FUN_1400207a0(lVar5 + 0x58,plVar6,&local_48);
    }
    else {
      *plVar6 = 0;
      plVar6[1] = 0;
      if (plStack_40 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_40 + 1) = (int)plStack_40[1] + 1;
        UNLOCK();
      }
      *plVar6 = local_48;
      plVar6[1] = (longlong)plStack_40;
      *(longlong *)(lVar5 + 0x60) = *(longlong *)(lVar5 + 0x60) + 0x10;
    }
    plVar6 = plStack_40;
    if (plStack_40 != (longlong *)0x0) {
      LOCK();
      plVar2 = plStack_40 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plStack_40)(plStack_40);
        LOCK();
        piVar1 = (int *)((longlong)plVar6 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar6 + 8))(plVar6);
        }
      }
    }
  }
  return param_2;
}


