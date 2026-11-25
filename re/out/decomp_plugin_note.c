=== FUN_1400d4f20 1400d4f20

int FUN_1400d4f20(longlong param_1)

{
  longlong *plVar1;
  int *piVar2;
  longlong *plVar3;
  longlong lVar4;
  int iVar5;
  
  if (*(int *)(param_1 + 0x20) != 0) {
    iVar5 = *(int *)(param_1 + 0x20) + -1;
    *(int *)(param_1 + 0x20) = iVar5;
    if (iVar5 != 0) {
      return iVar5;
    }
  }
  plVar3 = *(longlong **)(param_1 + 0x10);
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    plVar1 = plVar3 + 1;
    lVar4 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar3)(plVar3);
      LOCK();
      piVar2 = (int *)((longlong)plVar3 + 0xc);
      iVar5 = *piVar2;
      *piVar2 = *piVar2 + -1;
      UNLOCK();
      if (iVar5 == 1) {
        (**(code **)(*plVar3 + 8))(plVar3);
      }
    }
  }
  FUN_140004c40(param_1,0x28);
  return 0;
}


=== FUN_1400d4fa0 1400d4fa0

undefined8 FUN_1400d4fa0(undefined8 *param_1,longlong *param_2,undefined8 *param_3)

{
  longlong lVar1;
  
  if ((param_3 == (undefined8 *)0x0) ||
     (((lVar1 = *param_2, lVar1 != DAT_140349030 && (lVar1 != DAT_140349010)) &&
      (lVar1 != DAT_140348fa0)))) {
    return 0;
  }
  *param_3 = param_1;
  (**(code **)*param_1)();
  return 1;
}


=== FUN_1400d4fe0 1400d4fe0

undefined4 FUN_1400d4fe0(longlong param_1)

{
  return *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x20);
}


=== FUN_1400d4ff0 1400d4ff0

void FUN_1400d4ff0(longlong param_1,undefined4 *param_2)

{
  if (param_2 != (undefined4 *)0x0) {
    *param_2 = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x24);
    param_2[1] = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x28);
    param_2[2] = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x2c);
    param_2[3] = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x30);
    param_2[4] = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x34);
    param_2[5] = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x38);
    param_2[6] = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x3c);
    param_2[7] = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x40);
    param_2[8] = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x4c);
    param_2[9] = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x50);
    param_2[10] = *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x44);
  }
  return;
}


=== FUN_1400d5080 1400d5080

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400d5080(longlong param_1,undefined4 *param_2)

{
  longlong *plVar1;
  uint *puVar2;
  longlong *plVar3;
  int *piVar4;
  int iVar5;
  longlong lVar6;
  undefined8 *puVar7;
  longlong *plVar8;
  undefined1 auStack_68 [32];
  longlong *local_48;
  longlong *local_40;
  longlong *local_38;
  longlong *plStack_30;
  ulonglong local_28;
  
  if (param_2 != (undefined4 *)0x0) {
    local_28 = DAT_1403f19c0 ^ (ulonglong)auStack_68;
    local_48 = (longlong *)FUN_1400f3188(0x58);
    if (local_48 == (longlong *)0x0) {
      plVar8 = (longlong *)0x0;
    }
    else {
      *local_48 = 0;
      local_48[1] = 0;
      *(undefined4 *)(local_48 + 1) = 1;
      *(undefined4 *)((longlong)local_48 + 0xc) = 1;
      *local_48 = (longlong)std::_Ref_count_obj2<UndoActionNoteProperty>::vftable;
      local_48[2] = 0;
      local_48[3] = 0;
      local_48[4] = 0;
      local_48[5] = 0;
      local_48[6] = 0;
      local_48[7] = 0;
      local_48[8] = 0;
      local_48[9] = 0;
      *(undefined1 *)(local_48 + 3) = 0;
      local_48[2] = (longlong)UndoActionNoteProperty::vftable;
      local_48[4] = 0;
      local_48[5] = 0;
      *(undefined1 *)(local_48 + 6) = 0;
      local_48[7] = 0;
      local_48[8] = 0;
      local_48[9] = 0;
      local_48[10] = 0;
      plVar8 = local_48;
    }
    plVar1 = plVar8 + 2;
    local_38 = plVar1;
    plStack_30 = plVar8;
    FUN_1400eff70(plVar1,param_1 + 8);
    *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x24) = *param_2;
    *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x28) = param_2[1];
    *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x2c) = param_2[2];
    *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x30) = param_2[3];
    *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x34) = param_2[4];
    *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x38) = param_2[5];
    *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x3c) = param_2[6];
    *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x40) = param_2[7];
    *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x4c) = param_2[8];
    *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x50) = param_2[9];
    *(undefined4 *)(*(longlong *)(param_1 + 8) + 0x44) = param_2[10];
    puVar2 = (uint *)(*(longlong *)(param_1 + 8) + 0x48);
    *puVar2 = *puVar2 | 1;
    FUN_1400f00e0(plVar1,param_1 + 8);
    lVar6 = *(longlong *)(*(longlong *)(param_1 + 0x18) + 400);
    if (plVar8 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
      UNLOCK();
    }
    local_48 = plVar1;
    local_40 = plVar8;
    if (((plVar1 != (longlong *)0x0) && (0 < *(int *)(lVar6 + 0x10))) && ((char)plVar8[3] == '\0'))
    {
      *(undefined1 *)(plVar8 + 3) = 1;
      puVar7 = *(undefined8 **)(lVar6 + 0x30);
      if (puVar7 == *(undefined8 **)(lVar6 + 0x38)) {
        FUN_140020c00(lVar6 + 0x28,puVar7,&local_48);
      }
      else {
        *puVar7 = 0;
        puVar7[1] = 0;
        if (plVar8 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
          UNLOCK();
        }
        *puVar7 = plVar1;
        puVar7[1] = plVar8;
        *(longlong *)(lVar6 + 0x30) = *(longlong *)(lVar6 + 0x30) + 0x10;
      }
    }
    plVar1 = local_40;
    if (local_40 != (longlong *)0x0) {
      LOCK();
      plVar3 = local_40 + 1;
      lVar6 = *plVar3;
      *(int *)plVar3 = (int)*plVar3 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*local_40)(local_40);
        LOCK();
        piVar4 = (int *)((longlong)plVar1 + 0xc);
        iVar5 = *piVar4;
        *piVar4 = *piVar4 + -1;
        UNLOCK();
        if (iVar5 == 1) {
          (**(code **)(*plVar1 + 8))(plVar1);
        }
      }
    }
    if (plVar8 != (longlong *)0x0) {
      LOCK();
      plVar1 = plVar8 + 1;
      lVar6 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plVar8)(plVar8);
        LOCK();
        piVar4 = (int *)((longlong)plVar8 + 0xc);
        iVar5 = *piVar4;
        *piVar4 = *piVar4 + -1;
        UNLOCK();
        if (iVar5 == 1) {
          (**(code **)(*plVar8 + 8))(plVar8);
        }
      }
    }
  }
  return;
}


=== FUN_1400d52e0 1400d52e0

longlong FUN_1400d52e0(longlong param_1)

{
  return *(longlong *)(*(longlong *)(param_1 + 8) + 0x60) -
         *(longlong *)(*(longlong *)(param_1 + 8) + 0x58) >> 4;
}


=== FUN_1400d5300 1400d5300

undefined8 FUN_1400d5300(longlong param_1,int param_2,longlong param_3)

{
  longlong lVar1;
  undefined8 uVar2;
  
  if (param_3 != 0) {
    lVar1 = *(longlong *)(*(longlong *)(param_1 + 8) + 0x58);
    if ((ulonglong)(longlong)param_2 <
        (ulonglong)(*(longlong *)(*(longlong *)(param_1 + 8) + 0x60) - lVar1 >> 4)) {
      uVar2 = FUN_1400d6170(param_1,(longlong)param_2 * 0x10 + lVar1);
      return uVar2;
    }
  }
  return 0;
}


=== FUN_1400d5330 1400d5330

undefined4 FUN_1400d5330(longlong param_1,longlong param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  longlong lVar5;
  longlong *plVar6;
  int iVar7;
  undefined4 uVar8;
  bool bVar9;
  undefined8 local_18;
  longlong *plStack_10;
  
  if (param_2 != 0) {
    lVar4 = *(longlong *)(param_1 + 8);
    lVar5 = *(longlong *)(lVar4 + 0x78);
    if ((lVar5 != 0) && (*(int *)(lVar5 + 8) != 0)) {
      local_18 = 0;
      plStack_10 = (longlong *)0x0;
      iVar7 = *(int *)(lVar5 + 8);
      do {
        if (iVar7 == 0) goto LAB_1400d5393;
        LOCK();
        iVar3 = *(int *)(lVar5 + 8);
        bVar9 = iVar7 == iVar3;
        if (bVar9) {
          *(int *)(lVar5 + 8) = iVar7 + 1;
        }
        else {
          iVar7 = iVar3;
        }
        UNLOCK();
      } while (!bVar9);
      local_18 = *(undefined8 *)(lVar4 + 0x70);
      plStack_10 = *(longlong **)(lVar4 + 0x78);
LAB_1400d5393:
      plVar6 = plStack_10;
      uVar8 = FUN_1400d6170(param_1,&local_18,param_2);
      if (plVar6 != (longlong *)0x0) {
        LOCK();
        plVar1 = plVar6 + 1;
        lVar4 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar4 == 1) {
          (**(code **)*plVar6)(plVar6);
          LOCK();
          piVar2 = (int *)((longlong)plVar6 + 0xc);
          iVar7 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar7 == 1) {
            (**(code **)(*plVar6 + 8))(plVar6);
          }
        }
      }
      return uVar8;
    }
  }
  return 0;
}


=== FUN_1400d5410 1400d5410

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400d5410(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  int *piVar2;
  longlong *plVar3;
  undefined8 uVar4;
  undefined8 *puVar5;
  longlong lVar6;
  char cVar7;
  int iVar8;
  undefined8 uVar9;
  undefined8 uVar10;
  longlong *plVar11;
  undefined1 auStack_78 [32];
  longlong *local_58;
  longlong *local_50;
  longlong *local_48;
  longlong *local_40;
  longlong *plStack_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_78;
  uVar10 = 0;
  local_48 = (longlong *)0x0;
  iVar8 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348fa0,&local_48);
  if (iVar8 != 0) {
    uVar4 = *(undefined8 *)(param_1 + 8);
    uVar9 = (**(code **)(*local_48 + 0x88))(local_48,&local_40);
    cVar7 = FUN_140047610(uVar4,uVar9);
    plVar11 = plStack_38;
    if (plStack_38 != (longlong *)0x0) {
      LOCK();
      plVar1 = plStack_38 + 1;
      lVar6 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar6 == 1) {
        (**(code **)*plStack_38)(plStack_38);
        LOCK();
        piVar2 = (int *)((longlong)plVar11 + 0xc);
        iVar8 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar8 == 1) {
          (**(code **)(*plVar11 + 8))(plVar11);
        }
      }
    }
    if (cVar7 != '\0') {
      local_58 = (longlong *)FUN_1400f3188(0x40);
      if (local_58 == (longlong *)0x0) {
        plVar11 = (longlong *)0x0;
      }
      else {
        *local_58 = 0;
        local_58[1] = 0;
        *(undefined4 *)(local_58 + 1) = 1;
        *(undefined4 *)((longlong)local_58 + 0xc) = 1;
        *local_58 = (longlong)std::_Ref_count_obj2<UndoActionNoteInsert>::vftable;
        local_58[2] = 0;
        local_58[3] = 0;
        local_58[4] = 0;
        local_58[5] = 0;
        local_58[6] = 0;
        local_58[7] = 0;
        *(undefined1 *)(local_58 + 3) = 0;
        local_58[2] = (longlong)UndoActionNoteInsert::vftable;
        local_58[4] = 0;
        local_58[5] = 0;
        local_58[6] = 0;
        local_58[7] = 0;
        plVar11 = local_58;
      }
      plVar1 = plVar11 + 2;
      local_40 = plVar1;
      plStack_38 = plVar11;
      uVar10 = (**(code **)(*local_48 + 0x88))(local_48,&local_58);
      FUN_1400f01f0(plVar1,uVar10);
      if (local_50 != (longlong *)0x0) {
        LOCK();
        plVar3 = local_50 + 1;
        lVar6 = *plVar3;
        *(int *)plVar3 = (int)*plVar3 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*local_50)(local_50);
          LOCK();
          piVar2 = (int *)((longlong)local_50 + 0xc);
          iVar8 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar8 == 1) {
            (**(code **)(*local_50 + 8))(local_50);
          }
        }
      }
      lVar6 = *(longlong *)(*(longlong *)(param_1 + 0x18) + 400);
      if (plVar11 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
        UNLOCK();
      }
      local_58 = plVar1;
      local_50 = plVar11;
      if (((plVar1 != (longlong *)0x0) && (0 < *(int *)(lVar6 + 0x10))) &&
         ((char)plVar11[3] == '\0')) {
        *(undefined1 *)(plVar11 + 3) = 1;
        puVar5 = *(undefined8 **)(lVar6 + 0x30);
        if (puVar5 == *(undefined8 **)(lVar6 + 0x38)) {
          FUN_140020c00(lVar6 + 0x28,puVar5,&local_58);
        }
        else {
          *puVar5 = 0;
          puVar5[1] = 0;
          if (plVar11 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar11 + 1) = (int)plVar11[1] + 1;
            UNLOCK();
          }
          *puVar5 = plVar1;
          puVar5[1] = plVar11;
          *(longlong *)(lVar6 + 0x30) = *(longlong *)(lVar6 + 0x30) + 0x10;
        }
      }
      plVar1 = local_50;
      if (local_50 != (longlong *)0x0) {
        LOCK();
        plVar3 = local_50 + 1;
        lVar6 = *plVar3;
        *(int *)plVar3 = (int)*plVar3 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*local_50)(local_50);
          LOCK();
          piVar2 = (int *)((longlong)plVar1 + 0xc);
          iVar8 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar8 == 1) {
            (**(code **)(*plVar1 + 8))(plVar1);
          }
        }
      }
      if (plVar11 != (longlong *)0x0) {
        LOCK();
        plVar1 = plVar11 + 1;
        lVar6 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*plVar11)(plVar11);
          LOCK();
          piVar2 = (int *)((longlong)plVar11 + 0xc);
          iVar8 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar8 == 1) {
            (**(code **)(*plVar11 + 8))(plVar11);
          }
        }
      }
      uVar10 = 1;
    }
  }
  if (local_48 != (longlong *)0x0) {
    (**(code **)(*local_48 + 8))();
  }
  return uVar10;
}


=== FUN_1400d56a0 1400d56a0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined1 FUN_1400d56a0(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  longlong *plVar2;
  int *piVar3;
  undefined8 *puVar4;
  longlong lVar5;
  undefined1 uVar6;
  int iVar7;
  undefined8 uVar8;
  undefined8 uVar9;
  longlong *plVar10;
  undefined1 auStack_78 [32];
  longlong *local_58;
  longlong *local_50;
  longlong *local_48;
  longlong *local_40;
  longlong *plStack_38;
  ulonglong local_30;
  
  local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_78;
  uVar6 = 0;
  local_48 = (longlong *)0x0;
  iVar7 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348fa0,&local_48);
  if (iVar7 != 0) {
    local_58 = (longlong *)FUN_1400f3188(0x40);
    if (local_58 == (longlong *)0x0) {
      plVar10 = (longlong *)0x0;
    }
    else {
      *local_58 = 0;
      local_58[1] = 0;
      *(undefined4 *)(local_58 + 1) = 1;
      *(undefined4 *)((longlong)local_58 + 0xc) = 1;
      *local_58 = (longlong)std::_Ref_count_obj2<UndoActionNoteDelete>::vftable;
      local_58[2] = 0;
      local_58[3] = 0;
      local_58[4] = 0;
      local_58[5] = 0;
      local_58[6] = 0;
      local_58[7] = 0;
      *(undefined1 *)(local_58 + 3) = 0;
      local_58[4] = 0;
      local_58[5] = 0;
      local_58[6] = 0;
      local_58[7] = 0;
      local_58[2] = (longlong)UndoActionNoteDelete::vftable;
      plVar10 = local_58;
    }
    plVar1 = plVar10 + 2;
    local_40 = plVar1;
    plStack_38 = plVar10;
    uVar8 = (**(code **)(*local_48 + 0x88))(local_48,&local_58);
    FUN_1400f01f0(plVar1,uVar8);
    if (local_50 != (longlong *)0x0) {
      LOCK();
      plVar2 = local_50 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*local_50)(local_50);
        LOCK();
        piVar3 = (int *)((longlong)local_50 + 0xc);
        iVar7 = *piVar3;
        *piVar3 = *piVar3 + -1;
        UNLOCK();
        if (iVar7 == 1) {
          (**(code **)(*local_50 + 8))(local_50);
        }
      }
    }
    lVar5 = *(longlong *)(*(longlong *)(param_1 + 0x18) + 400);
    if (plVar10 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
      UNLOCK();
    }
    local_58 = plVar1;
    local_50 = plVar10;
    if (((plVar1 != (longlong *)0x0) && (0 < *(int *)(lVar5 + 0x10))) && ((char)plVar10[3] == '\0'))
    {
      *(undefined1 *)(plVar10 + 3) = 1;
      puVar4 = *(undefined8 **)(lVar5 + 0x30);
      if (puVar4 == *(undefined8 **)(lVar5 + 0x38)) {
        FUN_140020c00(lVar5 + 0x28,puVar4,&local_58);
      }
      else {
        *puVar4 = 0;
        puVar4[1] = 0;
        if (plVar10 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
          UNLOCK();
        }
        *puVar4 = plVar1;
        puVar4[1] = plVar10;
        *(longlong *)(lVar5 + 0x30) = *(longlong *)(lVar5 + 0x30) + 0x10;
      }
    }
    plVar1 = local_50;
    if (local_50 != (longlong *)0x0) {
      LOCK();
      plVar2 = local_50 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*local_50)(local_50);
        LOCK();
        piVar3 = (int *)((longlong)plVar1 + 0xc);
        iVar7 = *piVar3;
        *piVar3 = *piVar3 + -1;
        UNLOCK();
        if (iVar7 == 1) {
          (**(code **)(*plVar1 + 8))(plVar1);
        }
      }
    }
    uVar8 = *(undefined8 *)(param_1 + 8);
    uVar9 = (**(code **)(*local_48 + 0x88))(local_48,&local_58);
    uVar6 = FUN_140047450(uVar8,uVar9);
    plVar1 = local_50;
    if (local_50 != (longlong *)0x0) {
      LOCK();
      plVar2 = local_50 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*local_50)(local_50);
        LOCK();
        piVar3 = (int *)((longlong)plVar1 + 0xc);
        iVar7 = *piVar3;
        *piVar3 = *piVar3 + -1;
        UNLOCK();
        if (iVar7 == 1) {
          (**(code **)(*plVar1 + 8))(plVar1);
        }
      }
    }
    if (plVar10 != (longlong *)0x0) {
      LOCK();
      plVar1 = plVar10 + 1;
      lVar5 = *plVar1;
      *(int *)plVar1 = (int)*plVar1 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar10)(plVar10);
        LOCK();
        piVar3 = (int *)((longlong)plVar10 + 0xc);
        iVar7 = *piVar3;
        *piVar3 = *piVar3 + -1;
        UNLOCK();
        if (iVar7 == 1) {
          (**(code **)(*plVar10 + 8))(plVar10);
        }
      }
    }
  }
  if (local_48 != (longlong *)0x0) {
    (**(code **)(*local_48 + 8))();
  }
  return uVar6;
}


=== FUN_1400d5920 1400d5920

undefined4 FUN_1400d5920(longlong param_1,longlong param_2)

{
  longlong *plVar1;
  int *piVar2;
  int iVar3;
  longlong lVar4;
  undefined4 uVar5;
  undefined8 uVar6;
  undefined1 local_18 [8];
  longlong *local_10;
  
  if (param_2 == 0) {
    return 0;
  }
  uVar6 = FUN_140047950(*(undefined8 *)(param_1 + 8),local_18);
  uVar5 = FUN_1400d6170(param_1,uVar6,param_2);
  if (local_10 != (longlong *)0x0) {
    LOCK();
    plVar1 = local_10 + 1;
    lVar4 = *plVar1;
    *(int *)plVar1 = (int)*plVar1 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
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
  return uVar5;
}


=== FUN_1400d59c0 1400d59c0

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400d59c0(longlong param_1,longlong *param_2,int param_3)

{
  longlong *plVar1;
  longlong *plVar2;
  int *piVar3;
  undefined8 uVar4;
  longlong lVar5;
  int iVar6;
  undefined8 *puVar7;
  longlong *plVar8;
  undefined1 auStack_78 [32];
  longlong *local_58;
  longlong *local_50;
  longlong *local_48;
  longlong *local_40;
  longlong *plStack_38;
  ulonglong local_30;
  
  if (param_2 != (longlong *)0x0) {
    local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_78;
    local_48 = (longlong *)0x0;
    iVar6 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348fa0,&local_48);
    if (iVar6 != 0) {
      local_58 = (longlong *)FUN_1400f3188(0x58);
      if (local_58 == (longlong *)0x0) {
        plVar8 = (longlong *)0x0;
      }
      else {
        *local_58 = 0;
        local_58[1] = 0;
        *(undefined4 *)(local_58 + 1) = 1;
        *(undefined4 *)((longlong)local_58 + 0xc) = 1;
        *local_58 = (longlong)std::_Ref_count_obj2<UndoActionNoteProperty>::vftable;
        local_58[2] = 0;
        local_58[3] = 0;
        local_58[4] = 0;
        local_58[5] = 0;
        local_58[6] = 0;
        local_58[7] = 0;
        local_58[8] = 0;
        local_58[9] = 0;
        *(undefined1 *)(local_58 + 3) = 0;
        local_58[2] = (longlong)UndoActionNoteProperty::vftable;
        local_58[4] = 0;
        local_58[5] = 0;
        *(undefined1 *)(local_58 + 6) = 0;
        local_58[7] = 0;
        local_58[8] = 0;
        local_58[9] = 0;
        local_58[10] = 0;
        plVar8 = local_58;
      }
      plVar1 = plVar8 + 2;
      local_40 = plVar1;
      plStack_38 = plVar8;
      FUN_1400eff70(plVar1,param_1 + 8);
      uVar4 = *(undefined8 *)(param_1 + 8);
      puVar7 = (undefined8 *)(**(code **)(*local_48 + 0x88))(local_48,&local_58);
      FUN_140047b40(uVar4,*puVar7,param_3 != 0);
      if (local_50 != (longlong *)0x0) {
        LOCK();
        plVar2 = local_50 + 1;
        lVar5 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*local_50)(local_50);
          LOCK();
          piVar3 = (int *)((longlong)local_50 + 0xc);
          iVar6 = *piVar3;
          *piVar3 = *piVar3 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*local_50 + 8))(local_50);
          }
        }
      }
      FUN_1400f00e0(plVar1,param_1 + 8);
      lVar5 = *(longlong *)(*(longlong *)(param_1 + 0x18) + 400);
      if (plVar8 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
        UNLOCK();
      }
      local_58 = plVar1;
      local_50 = plVar8;
      if (((plVar1 != (longlong *)0x0) && (0 < *(int *)(lVar5 + 0x10))) && ((char)plVar8[3] == '\0')
         ) {
        *(undefined1 *)(plVar8 + 3) = 1;
        puVar7 = *(undefined8 **)(lVar5 + 0x30);
        if (puVar7 == *(undefined8 **)(lVar5 + 0x38)) {
          FUN_140020c00(lVar5 + 0x28,puVar7,&local_58);
        }
        else {
          *puVar7 = 0;
          puVar7[1] = 0;
          if (plVar8 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
            UNLOCK();
          }
          *puVar7 = plVar1;
          puVar7[1] = plVar8;
          *(longlong *)(lVar5 + 0x30) = *(longlong *)(lVar5 + 0x30) + 0x10;
        }
      }
      plVar1 = local_50;
      if (local_50 != (longlong *)0x0) {
        LOCK();
        plVar2 = local_50 + 1;
        lVar5 = *plVar2;
        *(int *)plVar2 = (int)*plVar2 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*local_50)(local_50);
          LOCK();
          piVar3 = (int *)((longlong)plVar1 + 0xc);
          iVar6 = *piVar3;
          *piVar3 = *piVar3 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar1 + 8))(plVar1);
          }
        }
      }
      if (plVar8 != (longlong *)0x0) {
        LOCK();
        plVar1 = plVar8 + 1;
        lVar5 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar8)(plVar8);
          LOCK();
          piVar3 = (int *)((longlong)plVar8 + 0xc);
          iVar6 = *piVar3;
          *piVar3 = *piVar3 + -1;
          UNLOCK();
          if (iVar6 == 1) {
            (**(code **)(*plVar8 + 8))(plVar8);
          }
        }
      }
    }
    if (local_48 != (longlong *)0x0) {
      (**(code **)(*local_48 + 8))();
    }
  }
  return;
}


=== FUN_1400d5c30 1400d5c30

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

void FUN_1400d5c30(longlong param_1,longlong *param_2)

{
  longlong *plVar1;
  int *piVar2;
  longlong *plVar3;
  longlong lVar4;
  undefined8 *puVar5;
  longlong lVar6;
  int iVar7;
  undefined8 uVar8;
  longlong *plVar9;
  longlong *plVar10;
  undefined1 auStack_78 [32];
  longlong *local_58;
  longlong *local_50;
  longlong *local_48;
  longlong *local_40;
  longlong *plStack_38;
  ulonglong local_30;
  
  if (param_2 != (longlong *)0x0) {
    local_30 = DAT_1403f19c0 ^ (ulonglong)auStack_78;
    local_48 = (longlong *)0x0;
    iVar7 = (**(code **)(*param_2 + 0x10))(param_2,&DAT_140348fa0,&local_48);
    if (iVar7 != 0) {
      local_58 = (longlong *)FUN_1400f3188(0x58);
      if (local_58 == (longlong *)0x0) {
        plVar10 = (longlong *)0x0;
      }
      else {
        *local_58 = 0;
        local_58[1] = 0;
        *(undefined4 *)(local_58 + 1) = 1;
        *(undefined4 *)((longlong)local_58 + 0xc) = 1;
        *local_58 = (longlong)std::_Ref_count_obj2<UndoActionNoteProperty>::vftable;
        local_58[2] = 0;
        local_58[3] = 0;
        local_58[4] = 0;
        local_58[5] = 0;
        local_58[6] = 0;
        local_58[7] = 0;
        local_58[8] = 0;
        local_58[9] = 0;
        *(undefined1 *)(local_58 + 3) = 0;
        local_58[2] = (longlong)UndoActionNoteProperty::vftable;
        local_58[4] = 0;
        local_58[5] = 0;
        *(undefined1 *)(local_58 + 6) = 0;
        local_58[7] = 0;
        local_58[8] = 0;
        local_58[9] = 0;
        local_58[10] = 0;
        plVar10 = local_58;
      }
      plVar1 = plVar10 + 2;
      local_40 = plVar1;
      plStack_38 = plVar10;
      uVar8 = (**(code **)(*local_48 + 0x88))(local_48,&local_58);
      FUN_1400eff70(plVar1,uVar8);
      plVar3 = local_50;
      if (local_50 != (longlong *)0x0) {
        LOCK();
        plVar9 = local_50 + 1;
        lVar6 = *plVar9;
        *(int *)plVar9 = (int)*plVar9 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*local_50)(local_50);
          LOCK();
          piVar2 = (int *)((longlong)plVar3 + 0xc);
          iVar7 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar7 == 1) {
            (**(code **)(*plVar3 + 8))(plVar3);
          }
        }
      }
      lVar6 = *(longlong *)(param_1 + 8);
      plVar9 = (longlong *)(**(code **)(*local_48 + 0x88))(local_48,&local_58);
      plVar3 = local_50;
      lVar4 = *plVar9;
      *(undefined4 *)(lVar4 + 0x24) = *(undefined4 *)(lVar6 + 0x24);
      *(undefined4 *)(lVar4 + 0x28) = *(undefined4 *)(lVar6 + 0x28);
      *(undefined4 *)(lVar4 + 0x2c) = *(undefined4 *)(lVar6 + 0x2c);
      *(undefined4 *)(lVar4 + 0x30) = *(undefined4 *)(lVar6 + 0x30);
      *(undefined4 *)(lVar4 + 0x34) = *(undefined4 *)(lVar6 + 0x34);
      *(undefined4 *)(lVar4 + 0x38) = *(undefined4 *)(lVar6 + 0x38);
      *(undefined4 *)(lVar4 + 0x3c) = *(undefined4 *)(lVar6 + 0x3c);
      *(undefined4 *)(lVar4 + 0x40) = *(undefined4 *)(lVar6 + 0x40);
      *(undefined4 *)(lVar4 + 0x4c) = *(undefined4 *)(lVar6 + 0x4c);
      *(undefined4 *)(lVar4 + 0x50) = *(undefined4 *)(lVar6 + 0x50);
      *(undefined4 *)(lVar4 + 0x44) = *(undefined4 *)(lVar6 + 0x44);
      if (local_50 != (longlong *)0x0) {
        LOCK();
        plVar9 = local_50 + 1;
        lVar6 = *plVar9;
        *(int *)plVar9 = (int)*plVar9 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*local_50)(local_50);
          LOCK();
          piVar2 = (int *)((longlong)plVar3 + 0xc);
          iVar7 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar7 == 1) {
            (**(code **)(*plVar3 + 8))(plVar3);
          }
        }
      }
      uVar8 = (**(code **)(*local_48 + 0x88))(local_48,&local_58);
      FUN_1400f00e0(plVar1,uVar8);
      if (local_50 != (longlong *)0x0) {
        LOCK();
        plVar3 = local_50 + 1;
        lVar6 = *plVar3;
        *(int *)plVar3 = (int)*plVar3 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*local_50)(local_50);
          LOCK();
          piVar2 = (int *)((longlong)local_50 + 0xc);
          iVar7 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar7 == 1) {
            (**(code **)(*local_50 + 8))(local_50);
          }
        }
      }
      lVar6 = *(longlong *)(*(longlong *)(param_1 + 0x18) + 400);
      if (plVar10 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
        UNLOCK();
      }
      local_58 = plVar1;
      local_50 = plVar10;
      if (((plVar1 != (longlong *)0x0) && (0 < *(int *)(lVar6 + 0x10))) &&
         ((char)plVar10[3] == '\0')) {
        *(undefined1 *)(plVar10 + 3) = 1;
        puVar5 = *(undefined8 **)(lVar6 + 0x30);
        if (puVar5 == *(undefined8 **)(lVar6 + 0x38)) {
          FUN_140020c00(lVar6 + 0x28,puVar5,&local_58);
        }
        else {
          *puVar5 = 0;
          puVar5[1] = 0;
          if (plVar10 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar10 + 1) = (int)plVar10[1] + 1;
            UNLOCK();
          }
          *puVar5 = plVar1;
          puVar5[1] = plVar10;
          *(longlong *)(lVar6 + 0x30) = *(longlong *)(lVar6 + 0x30) + 0x10;
        }
      }
      plVar1 = local_50;
      if (local_50 != (longlong *)0x0) {
        LOCK();
        plVar3 = local_50 + 1;
        lVar6 = *plVar3;
        *(int *)plVar3 = (int)*plVar3 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*local_50)(local_50);
          LOCK();
          piVar2 = (int *)((longlong)plVar1 + 0xc);
          iVar7 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar7 == 1) {
            (**(code **)(*plVar1 + 8))(plVar1);
          }
        }
      }
      if (plVar10 != (longlong *)0x0) {
        LOCK();
        plVar1 = plVar10 + 1;
        lVar6 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar6 == 1) {
          (**(code **)*plVar10)(plVar10);
          LOCK();
          piVar2 = (int *)((longlong)plVar10 + 0xc);
          iVar7 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar7 == 1) {
            (**(code **)(*plVar10 + 8))(plVar10);
          }
        }
      }
    }
    if (local_48 != (longlong *)0x0) {
      (**(code **)(*local_48 + 8))();
    }
  }
  return;
}


=== FUN_1400d5f50 1400d5f50

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined4 FUN_1400d5f50(longlong param_1,longlong param_2)

{
  longlong *plVar1;
  int *piVar2;
  longlong *plVar3;
  int iVar4;
  longlong lVar5;
  undefined4 uVar6;
  undefined8 uVar7;
  undefined1 auStack_58 [32];
  undefined4 local_38;
  undefined1 local_30 [8];
  longlong *local_28;
  longlong local_20;
  longlong *plStack_18;
  ulonglong local_10;
  
  local_10 = DAT_1403f19c0 ^ (ulonglong)auStack_58;
  local_38 = 0;
  if (param_2 == 0) {
    uVar6 = 0;
  }
  else {
    local_20 = 0;
    plStack_18 = (longlong *)0x0;
    FUN_140047d60(*(undefined8 *)(param_1 + 8),&local_20);
    if (local_20 == 0) {
      uVar6 = 0;
    }
    else {
      uVar7 = FUN_140047d60(*(undefined8 *)(param_1 + 8),local_30);
      local_38 = 1;
      uVar6 = FUN_1400d6170(param_1,uVar7,param_2);
      if (local_28 != (longlong *)0x0) {
        LOCK();
        plVar1 = local_28 + 1;
        lVar5 = *plVar1;
        *(int *)plVar1 = (int)*plVar1 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*local_28)(local_28);
          LOCK();
          piVar2 = (int *)((longlong)local_28 + 0xc);
          iVar4 = *piVar2;
          *piVar2 = *piVar2 + -1;
          UNLOCK();
          if (iVar4 == 1) {
            (**(code **)(*local_28 + 8))(local_28);
          }
        }
      }
    }
    plVar1 = plStack_18;
    if (plStack_18 != (longlong *)0x0) {
      LOCK();
      plVar3 = plStack_18 + 1;
      lVar5 = *plVar3;
      *(int *)plVar3 = (int)*plVar3 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plStack_18)(plStack_18);
        LOCK();
        piVar2 = (int *)((longlong)plVar1 + 0xc);
        iVar4 = *piVar2;
        *piVar2 = *piVar2 + -1;
        UNLOCK();
        if (iVar4 == 1) {
          (**(code **)(*plVar1 + 8))(plVar1);
        }
      }
    }
  }
  return uVar6;
}


=== FUN_1400d6060 1400d6060

void FUN_1400d6060(longlong param_1,uint param_2)

{
  longlong *plVar1;
  ulonglong uVar2;
  longlong *plVar3;
  
  uVar2 = (ulonglong)param_2;
  plVar3 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x60);
  plVar1 = *(longlong **)(*(longlong *)(param_1 + 8) + 0x58);
  if (plVar1 != plVar3) {
    do {
      *(int *)(*plVar1 + 0x4c) = *(int *)(*plVar1 + 0x4c) + (int)uVar2;
      FUN_140047e80(*plVar1,uVar2 & 0xffffffff);
      plVar1 = plVar1 + 2;
    } while (plVar1 != plVar3);
  }
  return;
}


=== FUN_1400d60a0 1400d60a0

void FUN_1400d60a0(longlong param_1,int param_2)

{
  longlong lVar1;
  int iVar2;
  undefined8 *puVar3;
  undefined8 *puVar4;
  
  lVar1 = *(longlong *)(param_1 + 8);
  iVar2 = *(int *)(lVar1 + 0x2c);
  *(int *)(lVar1 + 0x38) = (0x10 - *(int *)(lVar1 + 0x3c)) - *(int *)(lVar1 + 0x38);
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
    goto switchD_1400d60da_default;
  }
  *(int *)(lVar1 + 0x2c) = iVar2;
switchD_1400d60da_default:
  if (param_2 != 0) {
    puVar4 = *(undefined8 **)(lVar1 + 0x60);
    puVar3 = *(undefined8 **)(lVar1 + 0x58);
    if (puVar3 != puVar4) {
      do {
        FUN_140047ed0(*puVar3,1);
        puVar3 = puVar3 + 2;
      } while (puVar3 != puVar4);
    }
  }
  return;
}


=== FUN_1400d6140 1400d6140

undefined8 * FUN_1400d6140(longlong param_1,undefined8 *param_2)

{
  int *piVar1;
  
  *param_2 = 0;
  param_2[1] = 0;
  if (*(longlong *)(param_1 + 0x10) != 0) {
    LOCK();
    piVar1 = (int *)(*(longlong *)(param_1 + 0x10) + 8);
    *piVar1 = *piVar1 + 1;
    UNLOCK();
  }
  *param_2 = *(undefined8 *)(param_1 + 8);
  param_2[1] = *(undefined8 *)(param_1 + 0x10);
  return param_2;
}


