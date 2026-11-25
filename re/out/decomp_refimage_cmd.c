=== FUN_1400c9730 1400c9730

/* WARNING: Function: __security_check_cookie replaced with injection: security_check_cookie */

undefined8 FUN_1400c9730(longlong *param_1,longlong *param_2)

{
  int *piVar1;
  longlong *plVar2;
  int iVar3;
  longlong *plVar4;
  longlong lVar5;
  undefined8 *puVar6;
  longlong *plVar7;
  longlong *plVar8;
  longlong *plVar9;
  longlong *plVar10;
  undefined1 auStack_a8 [32];
  longlong *local_88;
  longlong *local_80;
  longlong *local_78;
  longlong *plStack_70;
  longlong *local_68;
  longlong *plStack_60;
  longlong *local_58;
  longlong *plStack_50;
  ulonglong local_48;
  
  local_48 = DAT_1403f19c0 ^ (ulonglong)auStack_a8;
  plVar10 = (longlong *)*param_2;
  plVar4 = (longlong *)param_2[1];
  local_68 = param_1;
  local_58 = param_2;
  if (plVar10 != plVar4) {
    do {
      plVar7 = (longlong *)FUN_1400f3188(0x30);
      if (plVar7 == (longlong *)0x0) {
        plVar7 = (longlong *)0x0;
      }
      else {
        *plVar7 = 0;
        plVar7[1] = 0;
        *(undefined4 *)(plVar7 + 1) = 1;
        *(undefined4 *)((longlong)plVar7 + 0xc) = 1;
        *plVar7 = (longlong)
                  std::_Ref_count_obj2<UndoActionEventDelete<ChuniChartEventTimeline>_>::vftable;
        plVar7[2] = 0;
        plVar7[3] = 0;
        plVar7[4] = 0;
        plVar7[5] = 0;
        *(undefined1 *)(plVar7 + 3) = 0;
        plVar7[4] = 0;
        plVar7[5] = 0;
        plVar7[2] = (longlong)UndoActionEventDelete<ChuniChartEventTimeline>::vftable;
      }
      plVar8 = plVar7 + 2;
      local_78 = plVar8;
      plStack_70 = plVar7;
      FUN_140007970(plVar7 + 4,plVar10);
      lVar5 = param_1[0x32];
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
        UNLOCK();
      }
      local_88 = plVar8;
      local_80 = plVar7;
      if (((plVar8 != (longlong *)0x0) && (0 < *(int *)(lVar5 + 0x10))) && ((char)plVar7[3] == '\0')
         ) {
        *(undefined1 *)(plVar7 + 3) = 1;
        puVar6 = *(undefined8 **)(lVar5 + 0x30);
        if (puVar6 == *(undefined8 **)(lVar5 + 0x38)) {
          FUN_140020c00(lVar5 + 0x28,puVar6,&local_88);
        }
        else {
          *puVar6 = 0;
          puVar6[1] = 0;
          if (plVar7 != (longlong *)0x0) {
            LOCK();
            *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
            UNLOCK();
          }
          *puVar6 = plVar8;
          puVar6[1] = plVar7;
          *(longlong *)(lVar5 + 0x30) = *(longlong *)(lVar5 + 0x30) + 0x10;
        }
      }
      plVar8 = local_80;
      if (local_80 != (longlong *)0x0) {
        LOCK();
        plVar9 = local_80 + 1;
        lVar5 = *plVar9;
        *(int *)plVar9 = (int)*plVar9 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*local_80)(local_80);
          LOCK();
          piVar1 = (int *)((longlong)plVar8 + 0xc);
          iVar3 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            (**(code **)(*plVar8 + 8))(plVar8);
          }
        }
      }
      lVar5 = param_1[0x30];
      if (*(longlong **)(lVar5 + 0x340) != *(longlong **)(lVar5 + 0x348)) {
        plVar8 = *(longlong **)(lVar5 + 0x340);
        do {
          plVar9 = plVar8 + 2;
          if (*(int *)(*plVar10 + 8) == *(int *)(*plVar8 + 8)) {
            FUN_14004d050();
            FUN_1400206a0(*(longlong *)(lVar5 + 0x348) + -0x10);
            *(longlong *)(lVar5 + 0x348) = *(longlong *)(lVar5 + 0x348) + -0x10;
            break;
          }
          plVar8 = plVar9;
        } while (plVar9 != *(longlong **)(lVar5 + 0x348));
      }
      if (plVar7 != (longlong *)0x0) {
        LOCK();
        plVar8 = plVar7 + 1;
        lVar5 = *plVar8;
        *(int *)plVar8 = (int)*plVar8 + -1;
        UNLOCK();
        if ((int)lVar5 == 1) {
          (**(code **)*plVar7)(plVar7);
          LOCK();
          piVar1 = (int *)((longlong)plVar7 + 0xc);
          iVar3 = *piVar1;
          *piVar1 = *piVar1 + -1;
          UNLOCK();
          if (iVar3 == 1) {
            (**(code **)(*plVar7 + 8))(plVar7);
          }
        }
      }
      plVar10 = plVar10 + 2;
    } while (plVar10 != plVar4);
  }
  plVar8 = local_68;
  plVar4 = (longlong *)local_58[4];
  plVar7 = local_68;
  for (plVar10 = (longlong *)local_58[3]; local_68 = plVar7, plVar10 != plVar4;
      plVar10 = plVar10 + 2) {
    plVar7 = (longlong *)FUN_1400f3188(0x30);
    if (plVar7 == (longlong *)0x0) {
      plVar7 = (longlong *)0x0;
    }
    else {
      *plVar7 = 0;
      plVar7[1] = 0;
      *(undefined4 *)(plVar7 + 1) = 1;
      *(undefined4 *)((longlong)plVar7 + 0xc) = 1;
      *plVar7 = (longlong)
                std::_Ref_count_obj2<UndoActionEventDelete<ChuniChartEventBPMChange>_>::vftable;
      plVar7[2] = 0;
      plVar7[3] = 0;
      plVar7[4] = 0;
      plVar7[5] = 0;
      *(undefined1 *)(plVar7 + 3) = 0;
      plVar7[4] = 0;
      plVar7[5] = 0;
      plVar7[2] = (longlong)UndoActionEventDelete<ChuniChartEventBPMChange>::vftable;
    }
    plVar9 = plVar7 + 2;
    local_78 = plVar9;
    plStack_70 = plVar7;
    FUN_140007970(plVar7 + 4,plVar10);
    lVar5 = param_1[0x32];
    if (plVar7 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
      UNLOCK();
    }
    local_88 = plVar9;
    local_80 = plVar7;
    if (((plVar9 != (longlong *)0x0) && (0 < *(int *)(lVar5 + 0x10))) && ((char)plVar7[3] == '\0'))
    {
      *(undefined1 *)(plVar7 + 3) = 1;
      puVar6 = *(undefined8 **)(lVar5 + 0x30);
      if (puVar6 == *(undefined8 **)(lVar5 + 0x38)) {
        FUN_140020c00(lVar5 + 0x28,puVar6,&local_88);
      }
      else {
        *puVar6 = 0;
        puVar6[1] = 0;
        if (plVar7 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar7 + 1) = (int)plVar7[1] + 1;
          UNLOCK();
        }
        *puVar6 = plVar9;
        puVar6[1] = plVar7;
        *(longlong *)(lVar5 + 0x30) = *(longlong *)(lVar5 + 0x30) + 0x10;
      }
    }
    plVar9 = local_80;
    if (local_80 != (longlong *)0x0) {
      LOCK();
      plVar2 = local_80 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*local_80)(local_80);
        LOCK();
        piVar1 = (int *)((longlong)plVar9 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar9 + 8))(plVar9);
        }
      }
    }
    lVar5 = plVar8[0x30];
    if (*(longlong **)(lVar5 + 0x358) != *(longlong **)(lVar5 + 0x360)) {
      plVar9 = *(longlong **)(lVar5 + 0x358);
      do {
        plVar2 = plVar9 + 2;
        if (*(int *)(*plVar10 + 8) == *(int *)(*plVar9 + 8)) {
          FUN_14004d050();
          FUN_1400206a0(*(longlong *)(lVar5 + 0x360) + -0x10);
          *(longlong *)(lVar5 + 0x360) = *(longlong *)(lVar5 + 0x360) + -0x10;
          break;
        }
        plVar9 = plVar2;
      } while (plVar2 != *(longlong **)(lVar5 + 0x360));
    }
    if (plVar7 != (longlong *)0x0) {
      LOCK();
      plVar9 = plVar7 + 1;
      lVar5 = *plVar9;
      *(int *)plVar9 = (int)*plVar9 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar7)(plVar7);
        LOCK();
        piVar1 = (int *)((longlong)plVar7 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar7 + 8))(plVar7);
        }
      }
    }
    plVar7 = local_68;
  }
  plVar4 = (longlong *)local_58[7];
  for (plVar10 = (longlong *)local_58[6]; plVar10 != plVar4; plVar10 = plVar10 + 2) {
    plVar8 = (longlong *)FUN_1400f3188(0x30);
    if (plVar8 == (longlong *)0x0) {
      plVar8 = (longlong *)0x0;
    }
    else {
      *plVar8 = 0;
      plVar8[1] = 0;
      *(undefined4 *)(plVar8 + 1) = 1;
      *(undefined4 *)((longlong)plVar8 + 0xc) = 1;
      *plVar8 = (longlong)
                std::_Ref_count_obj2<UndoActionEventDelete<ChuniChartEventBeatChange>_>::vftable;
      plVar8[2] = 0;
      plVar8[3] = 0;
      plVar8[4] = 0;
      plVar8[5] = 0;
      *(undefined1 *)(plVar8 + 3) = 0;
      plVar8[4] = 0;
      plVar8[5] = 0;
      plVar8[2] = (longlong)UndoActionEventDelete<ChuniChartEventBeatChange>::vftable;
    }
    plVar9 = plVar8 + 2;
    local_68 = plVar9;
    plStack_60 = plVar8;
    FUN_140007970(plVar8 + 4,plVar10);
    lVar5 = plVar7[0x32];
    if (plVar8 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
      UNLOCK();
    }
    local_88 = plVar9;
    local_80 = plVar8;
    if (((plVar9 != (longlong *)0x0) && (0 < *(int *)(lVar5 + 0x10))) && ((char)plVar8[3] == '\0'))
    {
      *(undefined1 *)(plVar8 + 3) = 1;
      puVar6 = *(undefined8 **)(lVar5 + 0x30);
      if (puVar6 == *(undefined8 **)(lVar5 + 0x38)) {
        FUN_140020c00(lVar5 + 0x28,puVar6,&local_88);
      }
      else {
        *puVar6 = 0;
        puVar6[1] = 0;
        if (plVar8 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
          UNLOCK();
        }
        *puVar6 = plVar9;
        puVar6[1] = plVar8;
        *(longlong *)(lVar5 + 0x30) = *(longlong *)(lVar5 + 0x30) + 0x10;
      }
    }
    plVar9 = local_80;
    if (local_80 != (longlong *)0x0) {
      LOCK();
      plVar2 = local_80 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*local_80)(local_80);
        LOCK();
        piVar1 = (int *)((longlong)plVar9 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar9 + 8))(plVar9);
        }
      }
    }
    lVar5 = plVar7[0x30];
    if (*(longlong **)(lVar5 + 0x370) != *(longlong **)(lVar5 + 0x378)) {
      plVar9 = *(longlong **)(lVar5 + 0x370);
      do {
        plVar2 = plVar9 + 2;
        if (*(int *)(*plVar10 + 8) == *(int *)(*plVar9 + 8)) {
          FUN_14004d050();
          FUN_1400206a0(*(longlong *)(lVar5 + 0x378) + -0x10);
          *(longlong *)(lVar5 + 0x378) = *(longlong *)(lVar5 + 0x378) + -0x10;
          break;
        }
        plVar9 = plVar2;
      } while (plVar2 != *(longlong **)(lVar5 + 0x378));
    }
    if (plVar8 != (longlong *)0x0) {
      LOCK();
      plVar9 = plVar8 + 1;
      lVar5 = *plVar9;
      *(int *)plVar9 = (int)*plVar9 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar8)(plVar8);
        LOCK();
        piVar1 = (int *)((longlong)plVar8 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar8 + 8))(plVar8);
        }
      }
    }
  }
  plVar10 = (longlong *)local_58[9];
  plVar4 = (longlong *)local_58[10];
  do {
    if (plVar10 == plVar4) {
      return 1;
    }
    plVar8 = (longlong *)FUN_1400f3188(0x30);
    if (plVar8 == (longlong *)0x0) {
      plVar8 = (longlong *)0x0;
    }
    else {
      *plVar8 = 0;
      plVar8[1] = 0;
      *(undefined4 *)(plVar8 + 1) = 1;
      *(undefined4 *)((longlong)plVar8 + 0xc) = 1;
      *plVar8 = (longlong)
                std::_Ref_count_obj2<UndoActionEventDelete<ChuniChartEventNoteSpeedModifier>_>::
                vftable;
      plVar8[2] = 0;
      plVar8[3] = 0;
      plVar8[4] = 0;
      plVar8[5] = 0;
      *(undefined1 *)(plVar8 + 3) = 0;
      plVar8[4] = 0;
      plVar8[5] = 0;
      plVar8[2] = (longlong)UndoActionEventDelete<ChuniChartEventNoteSpeedModifier>::vftable;
    }
    plVar9 = plVar8 + 2;
    local_58 = plVar9;
    plStack_50 = plVar8;
    FUN_140007970(plVar8 + 4,plVar10);
    lVar5 = plVar7[0x32];
    if (plVar8 != (longlong *)0x0) {
      LOCK();
      *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
      UNLOCK();
    }
    local_88 = plVar9;
    local_80 = plVar8;
    if (((plVar9 != (longlong *)0x0) && (0 < *(int *)(lVar5 + 0x10))) && ((char)plVar8[3] == '\0'))
    {
      *(undefined1 *)(plVar8 + 3) = 1;
      puVar6 = *(undefined8 **)(lVar5 + 0x30);
      if (puVar6 == *(undefined8 **)(lVar5 + 0x38)) {
        FUN_140020c00(lVar5 + 0x28,puVar6,&local_88);
      }
      else {
        *puVar6 = 0;
        puVar6[1] = 0;
        if (plVar8 != (longlong *)0x0) {
          LOCK();
          *(int *)(plVar8 + 1) = (int)plVar8[1] + 1;
          UNLOCK();
        }
        *puVar6 = plVar9;
        puVar6[1] = plVar8;
        *(longlong *)(lVar5 + 0x30) = *(longlong *)(lVar5 + 0x30) + 0x10;
      }
    }
    plVar9 = local_80;
    if (local_80 != (longlong *)0x0) {
      LOCK();
      plVar2 = local_80 + 1;
      lVar5 = *plVar2;
      *(int *)plVar2 = (int)*plVar2 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*local_80)(local_80);
        LOCK();
        piVar1 = (int *)((longlong)plVar9 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar9 + 8))(plVar9);
        }
      }
    }
    lVar5 = plVar7[0x30];
    if (*(longlong **)(lVar5 + 0x388) != *(longlong **)(lVar5 + 0x390)) {
      plVar9 = *(longlong **)(lVar5 + 0x388);
      do {
        plVar2 = plVar9 + 2;
        if (*(int *)(*plVar10 + 8) == *(int *)(*plVar9 + 8)) {
          FUN_14004d050();
          FUN_1400206a0(*(longlong *)(lVar5 + 0x390) + -0x10);
          *(longlong *)(lVar5 + 0x390) = *(longlong *)(lVar5 + 0x390) + -0x10;
          break;
        }
        plVar9 = plVar2;
      } while (plVar2 != *(longlong **)(lVar5 + 0x390));
    }
    if (plVar8 != (longlong *)0x0) {
      LOCK();
      plVar9 = plVar8 + 1;
      lVar5 = *plVar9;
      *(int *)plVar9 = (int)*plVar9 + -1;
      UNLOCK();
      if ((int)lVar5 == 1) {
        (**(code **)*plVar8)(plVar8);
        LOCK();
        piVar1 = (int *)((longlong)plVar8 + 0xc);
        iVar3 = *piVar1;
        *piVar1 = *piVar1 + -1;
        UNLOCK();
        if (iVar3 == 1) {
          (**(code **)(*plVar8 + 8))(plVar8);
        }
      }
    }
    plVar10 = plVar10 + 2;
  } while( true );
}


=== FUN_1400e7050 1400e7050

undefined8 * FUN_1400e7050(undefined8 *param_1)

{
  int *piVar1;
  int iVar2;
  longlong *plVar3;
  longlong lVar4;
  undefined8 *puVar5;
  undefined8 *puVar6;
  undefined8 *puVar7;
  longlong *plVar8;
  longlong *plVar9;
  undefined8 *puVar10;
  
  *param_1 = 0;
  param_1[1] = 0;
  puVar5 = (undefined8 *)FUN_1400f3188(0x58);
  puVar10 = param_1 + 1;
  if (puVar5 == (undefined8 *)0x0) {
    puVar7 = (undefined8 *)0x10;
    *puVar10 = 0;
    *param_1 = 0x10;
    puVar6 = (undefined8 *)0x10;
  }
  else {
    *puVar5 = 0;
    puVar5[1] = 0;
    *(undefined4 *)(puVar5 + 1) = 1;
    *(undefined4 *)((longlong)puVar5 + 0xc) = 1;
    *puVar5 = std::
              _Ref_count_obj2<`public:_static_class_std::shared_ptr<ChuniChartEventReferenceImage>___cdecl_ChuniChartObject::create<ChuniChartEventReferenceImage>(void)'::`2'::DummyClass>
              ::vftable;
    puVar5[2] = 0;
    puVar5[3] = 0;
    puVar5[4] = 0;
    puVar5[5] = 0;
    puVar5[6] = 0;
    puVar5[7] = 0;
    puVar5[8] = 0;
    puVar5[9] = 0;
    puVar5[4] = 0;
    puVar5[5] = 0;
    *(undefined4 *)(puVar5 + 3) = 0;
    *(undefined4 *)(puVar5 + 6) = 0;
    *(undefined4 *)((longlong)puVar5 + 0x34) = 1;
    puVar5[7] = 0;
    puVar5[8] = 0;
    puVar5[9] = 0;
    puVar5[10] = 7;
    *(undefined2 *)(puVar5 + 7) = 0;
    puVar5[2] = `public:_static_class_std::shared_ptr<ChuniChartEventReferenceImage>___cdecl_ChuniChartObject::create<ChuniChartEventReferenceImage>(void)'
                ::__l2::DummyClass::vftable;
    puVar7 = puVar5 + 2;
    *param_1 = puVar7;
    *puVar10 = puVar5;
    if (puVar7 == (undefined8 *)0x0) {
      plVar9 = (longlong *)0x0;
      puVar6 = (undefined8 *)0x0;
      goto LAB_1400e712e;
    }
    puVar6 = puVar7;
    if (puVar5 != (undefined8 *)0x0) {
      LOCK();
      *(int *)(puVar5 + 1) = *(int *)(puVar5 + 1) + 1;
      UNLOCK();
      puVar7 = (undefined8 *)*param_1;
    }
  }
  plVar9 = (longlong *)*puVar10;
LAB_1400e712e:
  plVar8 = (longlong *)0x0;
  puVar10 = (undefined8 *)0x0;
  if (plVar9 != (longlong *)0x0) {
    LOCK();
    *(int *)((longlong)plVar9 + 0xc) = *(int *)((longlong)plVar9 + 0xc) + 1;
    UNLOCK();
    plVar8 = plVar9;
    puVar10 = puVar6;
  }
  plVar3 = (longlong *)puVar7[3];
  puVar7[2] = puVar10;
  puVar7[3] = plVar8;
  if (plVar3 != (longlong *)0x0) {
    LOCK();
    piVar1 = (int *)((longlong)plVar3 + 0xc);
    iVar2 = *piVar1;
    *piVar1 = *piVar1 + -1;
    UNLOCK();
    if (iVar2 == 1) {
      (**(code **)(*plVar3 + 8))();
    }
  }
  if (plVar9 != (longlong *)0x0) {
    LOCK();
    plVar8 = plVar9 + 1;
    lVar4 = *plVar8;
    *(int *)plVar8 = (int)*plVar8 + -1;
    UNLOCK();
    if ((int)lVar4 == 1) {
      (**(code **)*plVar9)(plVar9);
      LOCK();
      piVar1 = (int *)((longlong)plVar9 + 0xc);
      iVar2 = *piVar1;
      *piVar1 = *piVar1 + -1;
      UNLOCK();
      if (iVar2 == 1) {
        (**(code **)(*plVar9 + 8))(plVar9);
      }
    }
  }
  return param_1;
}


