=== FUN_1400d6170 1400d6170

undefined8 FUN_1400d6170(longlong param_1,undefined8 *param_2,undefined8 *param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  undefined8 uVar4;
  longlong *plVar5;
  longlong lVar6;
  undefined8 *puVar7;
  
  if (param_3 == (undefined8 *)0x0) {
    return 0;
  }
  puVar7 = (undefined8 *)FUN_1400f3188(0x28);
  if (puVar7 != (undefined8 *)0x0) {
    puVar7[4] = 0;
    *puVar7 = CMargretePluginNoteImpl::vftable;
    puVar7[1] = 0;
    puVar7[2] = 0;
    puVar7[3] = 0;
  }
  if (*(code **)*puVar7 == FUN_1400d4f10) {
    *(int *)(puVar7 + 4) = *(int *)(puVar7 + 4) + 1;
  }
  else {
    (**(code **)*puVar7)(puVar7);
  }
  puVar7[3] = *(undefined8 *)(param_1 + 0x18);
  if (param_2[1] != 0) {
    LOCK();
    piVar1 = (int *)(param_2[1] + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  uVar4 = param_2[1];
  plVar5 = (longlong *)puVar7[2];
  puVar7[1] = *param_2;
  puVar7[2] = uVar4;
  if (plVar5 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar5 + 1;
    lVar6 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*plVar5)(plVar5);
      LOCK();
      piVar1 = (int *)((longlong)plVar5 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar5 + 8))(plVar5);
      }
    }
  }
  *param_3 = puVar7;
  return 1;
}


=== FUN_140047610 140047610

undefined8 FUN_140047610(longlong param_1,longlong *param_2)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  int iVar5;
  longlong lVar6;
  longlong lVar7;
  longlong *plVar8;
  longlong *plVar9;
  undefined8 uVar10;
  bool bVar11;
  undefined1 local_38;
  
  uVar10 = 0;
  plVar8 = (longlong *)0x0;
  lVar6 = *(longlong *)(param_1 + 0x18);
  if (lVar6 != 0) {
    iVar5 = *(int *)(lVar6 + 8);
    do {
      if (iVar5 == 0) goto LAB_14004765d;
      LOCK();
      iVar2 = *(int *)(lVar6 + 8);
      bVar11 = iVar5 == iVar2;
      if (bVar11) {
        *(int *)(lVar6 + 8) = iVar5 + 1;
      }
      else {
        iVar5 = iVar2;
      }
      UNLOCK();
    } while (!bVar11);
    uVar10 = *(undefined8 *)(param_1 + 0x10);
    plVar8 = *(longlong **)(param_1 + 0x18);
  }
LAB_14004765d:
  lVar6 = FUN_1402cebe8(uVar10,0,&ChuniChartObject::RTTI_Type_Descriptor,
                        &ChuniNote::RTTI_Type_Descriptor,0);
  plVar9 = plVar8;
  plVar3 = (longlong *)0x0;
  if (lVar6 == 0) {
    plVar9 = (longlong *)0x0;
    plVar3 = plVar8;
  }
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    plVar8 = plVar3 + 1;
    lVar4 = *plVar8;
    *(int *)plVar8 = (int)*plVar8 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar3)(plVar3);
      LOCK();
      piVar1 = (int *)((longlong)plVar3 + 0xc);
      iVar5 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar5 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3);
      }
    }
  }
  lVar4 = *param_2;
  lVar7 = 0;
  plVar8 = (longlong *)0x0;
  if (plVar9 != (longlong *)0x0) {
    LOCK();
    *(int *)((longlong)plVar9 + 0xc) = *(int *)((longlong)plVar9 + 0xc) + 1;
    UNLOCK();
    lVar7 = lVar6;
    plVar8 = plVar9;
  }
  *(longlong *)(lVar4 + 0x70) = lVar7;
  plVar3 = *(longlong **)(lVar4 + 0x78);
  *(longlong **)(lVar4 + 0x78) = plVar8;
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    piVar1 = (int *)((longlong)plVar3 + 0xc);
    iVar5 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar5 == 1) {
      (**(code **)(*plVar3 + 8))();
    }
  }
  if (plVar9 != (longlong *)0x0) {
    LOCK();
    plVar8 = plVar9 + 1;
    lVar6 = *plVar8;
    *(int *)plVar8 = (int)*plVar8 + -1;
    UNLOCK();
    if ((int)lVar6 == 1) {
      (**(code **)*plVar9)(plVar9);
      LOCK();
      piVar1 = (int *)((longlong)plVar9 + 0xc);
      iVar5 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar5 == 1) {
        (**(code **)(*plVar9 + 8))(plVar9);
      }
    }
  }
  plVar8 = *(longlong **)(param_1 + 0x60);
  if (plVar8 == *(longlong **)(param_1 + 0x68)) {
    FUN_1400207a0(param_1 + 0x58,plVar8,param_2);
  }
  else {
    *plVar8 = 0;
    plVar8[1] = 0;
    if (param_2[1] != 0) {
      LOCK();
      piVar1 = (int *)(param_2[1] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    *plVar8 = *param_2;
    plVar8[1] = param_2[1];
    *(longlong *)(param_1 + 0x60) = *(longlong *)(param_1 + 0x60) + 0x10;
  }
  FUN_14004d120(*(longlong *)(param_1 + 0x58),*(longlong *)(param_1 + 0x60),
                *(longlong *)(param_1 + 0x60) - *(longlong *)(param_1 + 0x58) >> 4,local_38);
  return 1;
}


=== FUN_140047450 140047450

undefined8 FUN_140047450(longlong param_1,longlong *param_2)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  longlong *plVar6;
  
  if (param_2[1] != 0) {
    LOCK();
    piVar1 = (int *)(param_2[1] + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  plVar4 = (longlong *)param_2[1];
  for (plVar6 = *(longlong **)(param_1 + 0x58);
      (plVar6 != *(longlong **)(param_1 + 0x60) && (*plVar6 != *param_2)); plVar6 = plVar6 + 2) {
  }
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar4 + 1;
    lVar5 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar4)(plVar4);
      LOCK();
      piVar1 = (int *)((longlong)plVar4 + 0xc);
      iVar3 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  if (plVar6 == *(longlong **)(param_1 + 0x60)) {
    return 0;
  }
  FUN_14004d050(plVar6 + 2,*(longlong **)(param_1 + 0x60),plVar6);
  FUN_1400206a0(*(longlong *)(param_1 + 0x60) + -0x10);
  *(longlong *)(param_1 + 0x60) = *(longlong *)(param_1 + 0x60) + -0x10;
  return 1;
}


=== FUN_140047950 140047950

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

longlong * FUN_140047950(longlong param_1,longlong *param_2)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  undefined8 *puVar4;
  longlong lVar5;
  longlong *plVar6;
  longlong lVar7;
  undefined8 *puVar8;
  longlong lVar9;
  undefined1 auStack_68 [32];
  undefined4 local_48;
  longlong *local_40;
  longlong local_38;
  longlong *plStack_30;
  ulonglong local_28;
  
  local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  local_48 = 0;
  *param_2 = 0;
  param_2[1] = 0;
  local_40 = param_2;
  FUN_14004cee0(param_2);
  local_48 = 1;
  *(undefined4 *)(*param_2 + 0x20) = *(undefined4 *)(param_1 + 0x20);
  *(undefined4 *)(*param_2 + 0x24) = *(undefined4 *)(param_1 + 0x24);
  *(undefined4 *)(*param_2 + 0x28) = *(undefined4 *)(param_1 + 0x28);
  *(undefined4 *)(*param_2 + 0x2c) = *(undefined4 *)(param_1 + 0x2c);
  *(undefined4 *)(*param_2 + 0x30) = *(undefined4 *)(param_1 + 0x30);
  *(undefined4 *)(*param_2 + 0x34) = *(undefined4 *)(param_1 + 0x34);
  *(undefined4 *)(*param_2 + 0x38) = *(undefined4 *)(param_1 + 0x38);
  *(undefined4 *)(*param_2 + 0x3c) = *(undefined4 *)(param_1 + 0x3c);
  *(undefined4 *)(*param_2 + 0x40) = *(undefined4 *)(param_1 + 0x40);
  *(undefined4 *)(*param_2 + 0x4c) = *(undefined4 *)(param_1 + 0x4c);
  *(undefined4 *)(*param_2 + 0x50) = *(undefined4 *)(param_1 + 0x50);
  *(undefined4 *)(*param_2 + 0x44) = *(undefined4 *)(param_1 + 0x44);
  puVar4 = *(undefined8 **)(param_1 + 0x60);
  for (puVar8 = *(undefined8 **)(param_1 + 0x58); puVar8 != puVar4; puVar8 = puVar8 + 2) {
    local_38 = 0;
    plStack_30 = (longlong *)0x0;
    FUN_140047950(*puVar8,&local_38);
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
    *(longlong *)(local_38 + 0x70) = lVar7;
    plVar6 = *(longlong **)(local_38 + 0x78);
    *(longlong *)(local_38 + 0x78) = lVar9;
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
      FUN_1400207a0(lVar5 + 0x58,plVar6,&local_38);
    }
    else {
      *plVar6 = 0;
      plVar6[1] = 0;
      if (plStack_30 != (longlong *)0x0) {
        LOCK();
        *(int *)(plStack_30 + 1) = (int)plStack_30[1] + 1;
        UNLOCK();
      }
      *plVar6 = local_38;
      plVar6[1] = (longlong)plStack_30;
      *(longlong *)(lVar5 + 0x60) = *(longlong *)(lVar5 + 0x60) + 0x10;
    }
    plVar6 = plStack_30;
    if (plStack_30 != (longlong *)0x0) {
      LOCK();
      plVar2 = plStack_30 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plStack_30)(plStack_30);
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


=== FUN_140047b40 140047b40

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_140047b40(longlong param_1,longlong param_2,char param_3)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong *plVar4;
  longlong *plVar5;
  longlong lVar6;
  int iVar7;
  longlong *plVar8;
  longlong *plVar9;
  bool bVar10;
  undefined1 auStack_68 [32];
  undefined1 local_48;
  longlong local_40;
  longlong *plStack_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
  if (*(int *)(param_1 + 0x20) == *(int *)(param_2 + 0x20)) {
    *(undefined4 *)(param_1 + 0x24) = *(undefined4 *)(param_2 + 0x24);
    *(undefined4 *)(param_1 + 0x28) = *(undefined4 *)(param_2 + 0x28);
    *(undefined4 *)(param_1 + 0x2c) = *(undefined4 *)(param_2 + 0x2c);
    *(undefined4 *)(param_1 + 0x30) = *(undefined4 *)(param_2 + 0x30);
    *(undefined4 *)(param_1 + 0x34) = *(undefined4 *)(param_2 + 0x34);
    *(undefined4 *)(param_1 + 0x38) = *(undefined4 *)(param_2 + 0x38);
    *(undefined4 *)(param_1 + 0x3c) = *(undefined4 *)(param_2 + 0x3c);
    *(undefined4 *)(param_1 + 0x40) = *(undefined4 *)(param_2 + 0x40);
    *(undefined4 *)(param_1 + 0x4c) = *(undefined4 *)(param_2 + 0x4c);
    *(undefined4 *)(param_1 + 0x50) = *(undefined4 *)(param_2 + 0x50);
    *(undefined4 *)(param_1 + 0x44) = *(undefined4 *)(param_2 + 0x44);
    plVar4 = *(longlong **)(param_1 + 0x60);
    for (plVar9 = *(longlong **)(param_1 + 0x58); plVar9 != plVar4; plVar9 = plVar9 + 2) {
      if (plVar9[1] != 0) {
        LOCK();
        piVar1 = (int *)(plVar9[1] + 8);
        *piVar1 = *piVar1 + 1;
        UNLOCK();
      }
      plVar5 = (longlong *)plVar9[1];
      plVar8 = *(longlong **)(param_2 + 0x58);
      if (plVar8 != *(longlong **)(param_2 + 0x60)) {
        do {
          if (*(int *)(*plVar9 + 0x20) == *(int *)(*plVar8 + 0x20)) break;
          plVar8 = plVar8 + 2;
        } while (plVar8 != *(longlong **)(param_2 + 0x60));
      }
      if (plVar5 != (longlong *)0x0) {
        LOCK();
        plVar2 = plVar5 + 1;
        lVar6 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*plVar5)(plVar5);
          LOCK();
          piVar1 = (int *)((longlong)plVar5 + 0xc);
          iVar7 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar7 == 1) {
            (**(code **)(*plVar5 + 8))(plVar5);
          }
        }
      }
      if (plVar8 != *(longlong **)(param_2 + 0x60)) {
        FUN_140047b40(*plVar9,*plVar8,0);
      }
    }
    FUN_14004d120(*(longlong *)(param_1 + 0x58),*(longlong *)(param_1 + 0x60),
                  *(longlong *)(param_1 + 0x60) - *(longlong *)(param_1 + 0x58) >> 4,local_48);
    local_40 = 0;
    plStack_38 = (longlong *)0x0;
    lVar6 = *(longlong *)(param_1 + 0x78);
    if (lVar6 != 0) {
      iVar7 = *(int *)(lVar6 + 8);
      do {
        if (iVar7 == 0) goto LAB_140047cbc;
        LOCK();
        iVar3 = *(int *)(lVar6 + 8);
        bVar10 = iVar7 == iVar3;
        if (bVar10) {
          *(int *)(lVar6 + 8) = iVar7 + 1;
        }
        else {
          iVar7 = iVar3;
        }
        UNLOCK();
      } while (!bVar10);
      local_40 = *(longlong *)(param_1 + 0x70);
      plStack_38 = *(longlong **)(param_1 + 0x78);
    }
LAB_140047cbc:
    plVar9 = plStack_38;
    if ((local_40 != 0) && (param_3 != '\0')) {
      FUN_14004d120(*(longlong *)(local_40 + 0x58),*(longlong *)(local_40 + 0x60),
                    *(longlong *)(local_40 + 0x60) - *(longlong *)(local_40 + 0x58) >> 4,local_48);
    }
    if (plVar9 != (longlong *)0x0) {
      LOCK();
      plVar4 = plVar9 + 1;
      lVar6 = *plVar4;
      *(int *)plVar4 = (int)*plVar4 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar9)(plVar9);
        LOCK();
        piVar1 = (int *)((longlong)plVar9 + 0xc);
        iVar7 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar7 == 1) {
          (**(code **)(*plVar9 + 8))(plVar9);
        }
      }
    }
  }
  return;
}


=== FUN_140047d60 140047d60

longlong * FUN_140047d60(longlong param_1,longlong *param_2)

{
  int *piVar1;
  int iVar2;
  longlong lVar3;
  int iVar4;
  longlong lVar5;
  longlong *plVar6;
  longlong *plVar7;
  longlong lVar8;
  undefined8 uVar9;
  longlong lVar10;
  bool bVar11;
  
  *param_2 = 0;
  param_2[1] = 0;
  uVar9 = 0;
  plVar7 = (longlong *)0x0;
  lVar5 = *(longlong *)(param_1 + 0x18);
  if (lVar5 != 0) {
    iVar4 = *(int *)(lVar5 + 8);
    do {
      if (iVar4 == 0) goto LAB_140047da8;
      LOCK();
      iVar2 = *(int *)(lVar5 + 8);
      bVar11 = iVar4 == iVar2;
      if (bVar11) {
        *(int *)(lVar5 + 8) = iVar4 + 1;
      }
      else {
        iVar4 = iVar2;
      }
      UNLOCK();
    } while (!bVar11);
    uVar9 = *(undefined8 *)(param_1 + 0x10);
    plVar7 = *(longlong **)(param_1 + 0x18);
  }
LAB_140047da8:
  lVar5 = FUN_1402cebe8(uVar9,0,&ChuniChartObject::RTTI_Type_Descriptor,
                        &ChuniNote::RTTI_Type_Descriptor,0);
  if (lVar5 == 0) {
    plVar6 = (longlong *)0x0;
    lVar5 = 0;
  }
  else {
    plVar6 = plVar7;
    plVar7 = (longlong *)0x0;
  }
  *param_2 = lVar5;
  param_2[1] = (longlong)plVar6;
  do {
    while( true ) {
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        plVar6 = plVar7 + 1;
        lVar5 = *plVar6;
        *(int *)plVar6 = (int)*plVar6 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar7)(plVar7);
          LOCK();
          piVar1 = (int *)((longlong)plVar7 + 0xc);
          iVar4 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar4 == 1) {
            (**(code **)(*plVar7 + 8))(plVar7);
          }
        }
      }
      lVar5 = *param_2;
      lVar3 = *(longlong *)(lVar5 + 0x78);
      if ((lVar3 == 0) || (*(int *)(lVar3 + 8) == 0)) {
        return param_2;
      }
      lVar8 = 0;
      lVar10 = 0;
      iVar4 = *(int *)(lVar3 + 8);
      if (iVar4 != 0) break;
LAB_140047e55:
      *param_2 = lVar8;
      plVar7 = (longlong *)param_2[1];
      param_2[1] = lVar10;
    }
    do {
      LOCK();
      iVar2 = *(int *)(lVar3 + 8);
      bVar11 = iVar4 == iVar2;
      if (bVar11) {
        *(int *)(lVar3 + 8) = iVar4 + 1;
      }
      else {
        iVar4 = iVar2;
      }
      UNLOCK();
      if (bVar11) {
        lVar8 = *(longlong *)(lVar5 + 0x70);
        lVar10 = *(longlong *)(lVar5 + 0x78);
        goto LAB_140047e55;
      }
    } while (iVar4 != 0);
    *param_2 = 0;
    plVar7 = (longlong *)param_2[1];
    param_2[1] = 0;
  } while( true );
}


=== FUN_140047ed0 140047ed0

void FUN_140047ed0(longlong param_1,char param_2)

{
  undefined8 *puVar1;
  int iVar2;
  undefined8 *puVar3;
  
  iVar2 = *(int *)(param_1 + 0x2c);
  *(int *)(param_1 + 0x38) = (0x10 - *(int *)(param_1 + 0x3c)) - *(int *)(param_1 + 0x38);
  switch(iVar2) {
  case 5:
  case 7:
  case 9:
  case 0xb:
    iVar2 = iVar2 + 1;
    break;
  case 6:
  case 8:
  case 10:
  case 0xc:
    iVar2 = iVar2 + -1;
    break;
  default:
    goto switchD_140047f08_default;
  }
  *(int *)(param_1 + 0x2c) = iVar2;
switchD_140047f08_default:
  if (param_2 != '\0') {
    puVar1 = *(undefined8 **)(param_1 + 0x60);
    for (puVar3 = *(undefined8 **)(param_1 + 0x58); puVar3 != puVar1; puVar3 = puVar3 + 2) {
      FUN_140047ed0(*puVar3,1);
    }
  }
  return;
}


=== FUN_1400eff70 1400eff70

void FUN_1400eff70(longlong param_1,longlong *param_2)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined8 uVar6;
  undefined8 uVar7;
  longlong lVar8;
  undefined8 *puVar9;
  undefined1 local_18 [8];
  longlong *local_10;
  
  if (*(char *)(param_1 + 0x20) == '\0') {
    if (param_2[1] != 0) {
      LOCK();
      piVar1 = (int *)(param_2[1] + 8);
      *piVar1 = *piVar1 + 1;
      UNLOCK();
    }
    plVar4 = *(longlong **)(param_1 + 0x18);
    lVar5 = param_2[1];
    *(longlong *)(param_1 + 0x10) = *param_2;
    *(longlong *)(param_1 + 0x18) = lVar5;
    if (plVar4 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar4 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar4)(plVar4);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
    puVar9 = (undefined8 *)FUN_14004cee0(local_18);
    uVar6 = *puVar9;
    uVar7 = puVar9[1];
    *puVar9 = 0;
    puVar9[1] = 0;
    plVar4 = *(longlong **)(param_1 + 0x30);
    *(undefined8 *)(param_1 + 0x28) = uVar6;
    *(undefined8 *)(param_1 + 0x30) = uVar7;
    if (plVar4 != (longlong *)0x0) {
      LOCK();
      plVar2 = plVar4 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar4)(plVar4);
        LOCK();
        piVar1 = (int *)((longlong)plVar4 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar4 + 8))(plVar4);
        }
      }
    }
    if (local_10 != (longlong *)0x0) {
      LOCK();
      plVar4 = local_10 + 1;
      lVar5 = *plVar4;
      *(int *)plVar4 = (int)*plVar4 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*local_10)(local_10);
        LOCK();
        piVar1 = (int *)((longlong)local_10 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*local_10 + 8))(local_10);
        }
      }
    }
    lVar5 = *param_2;
    lVar8 = *(longlong *)(param_1 + 0x28);
    *(undefined4 *)(lVar8 + 0x24) = *(undefined4 *)(lVar5 + 0x24);
    *(undefined4 *)(lVar8 + 0x28) = *(undefined4 *)(lVar5 + 0x28);
    *(undefined4 *)(lVar8 + 0x2c) = *(undefined4 *)(lVar5 + 0x2c);
    *(undefined4 *)(lVar8 + 0x30) = *(undefined4 *)(lVar5 + 0x30);
    *(undefined4 *)(lVar8 + 0x34) = *(undefined4 *)(lVar5 + 0x34);
    *(undefined4 *)(lVar8 + 0x38) = *(undefined4 *)(lVar5 + 0x38);
    *(undefined4 *)(lVar8 + 0x3c) = *(undefined4 *)(lVar5 + 0x3c);
    *(undefined4 *)(lVar8 + 0x40) = *(undefined4 *)(lVar5 + 0x40);
    *(undefined4 *)(lVar8 + 0x4c) = *(undefined4 *)(lVar5 + 0x4c);
    *(undefined4 *)(lVar8 + 0x50) = *(undefined4 *)(lVar5 + 0x50);
    *(undefined4 *)(lVar8 + 0x44) = *(undefined4 *)(lVar5 + 0x44);
    *(undefined1 *)(param_1 + 0x20) = 1;
  }
  return;
}


=== FUN_1400f00e0 1400f00e0

void FUN_1400f00e0(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  undefined8 uVar4;
  undefined8 uVar5;
  longlong *plVar6;
  longlong lVar7;
  longlong lVar8;
  undefined8 *puVar9;
  longlong *local_10;
  
  puVar9 = (undefined8 *)FUN_14004cee0();
  uVar4 = *puVar9;
  uVar5 = puVar9[1];
  *puVar9 = 0;
  puVar9[1] = 0;
  plVar6 = *(longlong **)(param_1 + 0x40);
  *(undefined8 *)(param_1 + 0x38) = uVar4;
  *(undefined8 *)(param_1 + 0x40) = uVar5;
  if (plVar6 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar6 + 1;
    lVar8 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*plVar6)(plVar6);
      LOCK();
      piVar2 = (int *)((longlong)plVar6 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*plVar6 + 8))(plVar6);
      }
    }
  }
  if (local_10 != (longlong *)0x0) {
    LOCK();
    plVar6 = local_10 + 1;
    lVar8 = *plVar6;
    *(int *)plVar6 = (int)*plVar6 + -1;
    UNLOCK();
    if ((int)lVar8 == 1) {
      (**(code **)*local_10)(local_10);
      LOCK();
      piVar2 = (int *)((longlong)local_10 + 0xc);
      iVar3 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar3 == 1) {
        (**(code **)(*local_10 + 8))(local_10);
      }
    }
  }
  lVar8 = *param_2;
  lVar7 = *(longlong *)(param_1 + 0x38);
  *(undefined4 *)(lVar7 + 0x24) = *(undefined4 *)(lVar8 + 0x24);
  *(undefined4 *)(lVar7 + 0x28) = *(undefined4 *)(lVar8 + 0x28);
  *(undefined4 *)(lVar7 + 0x2c) = *(undefined4 *)(lVar8 + 0x2c);
  *(undefined4 *)(lVar7 + 0x30) = *(undefined4 *)(lVar8 + 0x30);
  *(undefined4 *)(lVar7 + 0x34) = *(undefined4 *)(lVar8 + 0x34);
  *(undefined4 *)(lVar7 + 0x38) = *(undefined4 *)(lVar8 + 0x38);
  *(undefined4 *)(lVar7 + 0x3c) = *(undefined4 *)(lVar8 + 0x3c);
  *(undefined4 *)(lVar7 + 0x40) = *(undefined4 *)(lVar8 + 0x40);
  *(undefined4 *)(lVar7 + 0x4c) = *(undefined4 *)(lVar8 + 0x4c);
  *(undefined4 *)(lVar7 + 0x50) = *(undefined4 *)(lVar8 + 0x50);
  *(undefined4 *)(lVar7 + 0x44) = *(undefined4 *)(lVar8 + 0x44);
  return;
}


=== FUN_1400f01f0 1400f01f0

void FUN_1400f01f0(longlong param_1,longlong *param_2)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  longlong lVar6;
  int iVar7;
  undefined8 uVar8;
  undefined8 uVar9;
  bool bVar10;
  
  if (param_2[1] != 0) {
    LOCK();
    piVar1 = (int *)(param_2[1] + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  plVar4 = *(longlong **)(param_1 + 0x18);
  lVar5 = param_2[1];
  *(longlong *)(param_1 + 0x10) = *param_2;
  *(longlong *)(param_1 + 0x18) = lVar5;
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar4 + 1;
    lVar5 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar4)(plVar4);
      LOCK();
      piVar1 = (int *)((longlong)plVar4 + 0xc);
      iVar7 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  lVar5 = *param_2;
  uVar8 = 0;
  uVar9 = 0;
  lVar6 = *(longlong *)(lVar5 + 0x78);
  if (lVar6 != 0) {
    iVar7 = *(int *)(lVar6 + 8);
    do {
      if (iVar7 == 0) goto LAB_1400f0288;
      LOCK();
      iVar3 = *(int *)(lVar6 + 8);
      bVar10 = iVar7 == iVar3;
      if (bVar10) {
        *(int *)(lVar6 + 8) = iVar7 + 1;
      }
      else {
        iVar7 = iVar3;
      }
      UNLOCK();
    } while (!bVar10);
    uVar8 = *(undefined8 *)(lVar5 + 0x70);
    uVar9 = *(undefined8 *)(lVar5 + 0x78);
  }
LAB_1400f0288:
  plVar4 = *(longlong **)(param_1 + 0x28);
  *(undefined8 *)(param_1 + 0x20) = uVar8;
  *(undefined8 *)(param_1 + 0x28) = uVar9;
  if (plVar4 != (longlong *)0x0) {
    LOCK();
    plVar2 = plVar4 + 1;
    lVar5 = *plVar2;
    *(int *)plVar2 = (int)*plVar2 + -1;
    UNLOCK();
    if ((int)lVar5 == 1) {
      (**(code **)*plVar4)(plVar4);
      LOCK();
      piVar1 = (int *)((longlong)plVar4 + 0xc);
      iVar7 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar7 == 1) {
        (**(code **)(*plVar4 + 8))(plVar4);
      }
    }
  }
  return;
}


=== FUN_1400f02d0 1400f02d0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400f02d0(longlong *param_1)

{
  ulonglong *puVar1;
  longlong lVar2;
  longlong *plVar3;
  undefined4 *puVar4;
  int iVar5;
  longlong lVar6;
  undefined4 *puVar7;
  ulonglong uVar8;
  undefined4 *puVar9;
  ulonglong uVar11;
  ulonglong uVar10;
  undefined4 *puVar12;
  bool bVar13;
  undefined1 auStack_88 [32];
  undefined4 local_68;
  longlong local_60;
  undefined4 local_58 [2];
  ulonglong local_50;
  longlong lStack_48;
  longlong local_40;
  ulonglong local_38;
  
  local_38 = DAT_1403f19c0 ^ (ulonglong)auStack_88;
  if (((int)param_1[2] < 1) ||
     (iVar5 = (int)param_1[2] + -1, *(int *)(param_1 + 2) = iVar5, 0 < iVar5)) {
    return 0;
  }
  puVar1 = (ulonglong *)(param_1 + 5);
  lVar2 = param_1[6];
  uVar11 = *puVar1;
  if ((lVar2 - uVar11 & 0xfffffffffffffff0) != 0) {
    local_50 = 0;
    lStack_48 = 0;
    local_40 = 0;
    local_68 = (undefined4)param_1[4];
    if (&local_50 != puVar1) {
      local_40 = param_1[7];
      *puVar1 = 0;
      param_1[6] = 0;
      param_1[7] = 0;
      local_50 = uVar11;
      lStack_48 = lVar2;
    }
    lVar2 = lStack_48;
    uVar11 = local_50;
    puVar12 = (undefined4 *)param_1[9];
    puVar7 = puVar12 + (ulonglong)*(uint *)((longlong)param_1 + 0x14) * -8;
    local_60 = local_40;
    local_58[0] = local_68;
    if (puVar7 != puVar12) {
      puVar12 = (undefined4 *)param_1[9];
      puVar9 = puVar7;
      do {
        FUN_1400200e0(puVar9 + 2);
        puVar9 = puVar9 + 8;
      } while (puVar9 != puVar12);
      param_1[9] = (longlong)puVar7;
      puVar12 = puVar7;
    }
    if (puVar12 == (undefined4 *)param_1[10]) {
      FUN_1400f08a0(param_1 + 8,puVar12,local_58);
    }
    else {
      *puVar12 = local_68;
      local_40 = 0;
      lStack_48 = 0;
      local_50 = 0;
      *(ulonglong *)(puVar12 + 2) = uVar11;
      *(longlong *)(puVar12 + 4) = lVar2;
      *(longlong *)(puVar12 + 6) = local_60;
      param_1[9] = param_1[9] + 0x20;
    }
    puVar7 = (undefined4 *)param_1[9];
    puVar12 = (undefined4 *)param_1[8];
    puVar9 = puVar12;
    if ((ulonglong)param_1[1] < (ulonglong)((longlong)puVar7 - (longlong)puVar12 >> 5)) {
      while (puVar4 = puVar9 + 8, puVar4 != puVar7) {
        *puVar12 = *puVar4;
        FUN_1400f07f0(puVar12 + 2,puVar9 + 10);
        puVar12 = puVar12 + 8;
        puVar9 = puVar4;
      }
      FUN_1400200e0(param_1[9] + -0x18);
      param_1[9] = param_1[9] + -0x20;
    }
    *(undefined4 *)((longlong)param_1 + 0x14) = 0;
    *(int *)(param_1 + 4) = (int)param_1[4] + 1;
    plVar3 = (longlong *)*param_1;
    if (plVar3 != (longlong *)0x0) {
      if (*(char *)((longlong)param_1 + 0x1c) == '\0') {
        lVar2 = param_1[8];
        if (lVar2 == param_1[9]) {
          (**(code **)(*plVar3 + 200))(plVar3,0);
        }
        else {
          lVar6 = param_1[9] - lVar2 >> 5;
          if (lVar6 == 0) {
            bVar13 = (int)param_1[3] == 0;
          }
          else {
            bVar13 = (int)param_1[3] == *(int *)(lVar6 * 0x20 + -0x20 + lVar2);
          }
          (**(code **)(*plVar3 + 200))(plVar3,!bVar13);
        }
      }
      else {
        (**(code **)(*plVar3 + 200))(plVar3,1);
      }
    }
    FUN_1400200e0(&local_50);
  }
  if (0 < (int)param_1[2]) {
    uVar11 = param_1[6];
    uVar8 = *puVar1;
    if (uVar11 != uVar8) {
      do {
        uVar10 = uVar11 - 0x10;
        (**(code **)(**(longlong **)(uVar11 - 0x10) + 8))(*(longlong **)(uVar11 - 0x10),*param_1);
        uVar8 = *puVar1;
        uVar11 = uVar10;
      } while (uVar10 != uVar8);
    }
    if (uVar8 != param_1[6]) {
      FUN_140020260();
      param_1[6] = *puVar1;
    }
    *(undefined4 *)(param_1 + 2) = 0;
  }
  return 1;
}


=== FUN_1400f0560 1400f0560

undefined8 FUN_1400f0560(longlong *param_1)

{
  undefined8 *puVar1;
  uint uVar2;
  longlong lVar3;
  longlong lVar4;
  
  lVar4 = param_1[8];
  if (((ulonglong)(param_1[9] - lVar4 >> 5) <= (ulonglong)*(uint *)((longlong)param_1 + 0x14)) ||
     (*param_1 == 0)) {
    return 0;
  }
  uVar2 = *(uint *)((longlong)param_1 + 0x14) + 1;
  *(uint *)((longlong)param_1 + 0x14) = uVar2;
  lVar4 = ((param_1[9] - lVar4 >> 5) - (ulonglong)uVar2) * 0x20 + lVar4;
  lVar3 = *(longlong *)(lVar4 + 0x10);
  if (lVar3 != *(longlong *)(lVar4 + 8)) {
    do {
      puVar1 = (undefined8 *)(lVar3 + -0x10);
      lVar3 = lVar3 + -0x10;
      (**(code **)(*(longlong *)*puVar1 + 8))((longlong *)*puVar1,*param_1);
    } while (lVar3 != *(longlong *)(lVar4 + 8));
  }
  FUN_1400f0770(param_1);
  return 1;
}


=== FUN_1400f0600 1400f0600

undefined8 FUN_1400f0600(longlong *param_1)

{
  uint uVar1;
  undefined8 *puVar2;
  longlong lVar3;
  
  if ((*(int *)((longlong)param_1 + 0x14) == 0) || (*param_1 == 0)) {
    return 0;
  }
  uVar1 = *(int *)((longlong)param_1 + 0x14) - 1;
  *(uint *)((longlong)param_1 + 0x14) = uVar1;
  lVar3 = ((param_1[9] - param_1[8] >> 5) - (ulonglong)uVar1) * 0x20 + param_1[8];
  puVar2 = *(undefined8 **)(lVar3 + -0x18);
  if (puVar2 != *(undefined8 **)(lVar3 + -0x10)) {
    do {
      (**(code **)(*(longlong *)*puVar2 + 0x10))((longlong *)*puVar2,*param_1);
      puVar2 = puVar2 + 2;
    } while (puVar2 != *(undefined8 **)(lVar3 + -0x10));
  }
  FUN_1400f0770(param_1);
  return 1;
}


=== FUN_140020260 140020260

void FUN_140020260(longlong param_1,longlong param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  
  if (param_1 != param_2) {
    do {
      plVar4 = *(longlong **)(param_1 + 8);
      if (plVar4 != (longlong *)0x0) {
        LOCK();
        plVar1 = plVar4 + 1;
        lVar5 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar4)(plVar4);
          LOCK();
          piVar2 = (int *)((longlong)plVar4 + 0xc);
          iVar3 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            (**(code **)(*plVar4 + 8))(plVar4);
          }
        }
      }
      param_1 = param_1 + 0x10;
    } while (param_1 != param_2);
  }
  return;
}


